//! Sessão e registro de uma sessão por conta (`RF-NET-005`, `RF-NET-006`).
//!
//! O registro guarda no máximo uma sessão viva por conta. A revogação é local e imediata:
//! a sessão revogada falha antes de qualquer acesso a canal, mesmo que o socket ainda
//! esteja aberto. O handshake de fio continua dependendo de `LPRT-03`; aqui só vive a
//! validação de build e a máquina de estados da sessão.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

use tokio::sync::Mutex;

use crate::error::Erro;

/// Identificador local da sessão.
pub type SessaoId = u64;
/// Identificador da conta no control plane.
pub type ContaId = u64;

const CONECTADO: u8 = 1;
const AUTENTICADO: u8 = 2;
const FECHANDO: u8 = 3;
const FECHADO: u8 = 4;

/// Estado observável da sessão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    /// Socket aceito, handshake ainda não concluído.
    Conectado,
    /// Handshake validado; canal liberado.
    Autenticado,
    /// Fechamento em andamento; novas operações são recusadas.
    Fechando,
    /// Sessão encerrada ou revogada.
    Fechado,
}

impl Estado {
    fn de_codigo(codigo: u8) -> Self {
        match codigo {
            AUTENTICADO => Self::Autenticado,
            FECHANDO => Self::Fechando,
            FECHADO => Self::Fechado,
            _ => Self::Conectado,
        }
    }
}

/// Uma sessão de transporte; o socket é de propriedade do chamador.
#[derive(Debug)]
pub struct Sessao {
    id: SessaoId,
    conta: ContaId,
    estado: AtomicU8,
    revogada: AtomicBool,
}

impl Sessao {
    fn nova(id: SessaoId, conta: ContaId) -> Self {
        Self {
            id,
            conta,
            estado: AtomicU8::new(CONECTADO),
            revogada: AtomicBool::new(false),
        }
    }

    /// Identificador local.
    pub fn id(&self) -> SessaoId {
        self.id
    }

    /// Conta dona da sessão.
    pub fn conta(&self) -> ContaId {
        self.conta
    }

    /// Estado corrente.
    pub fn estado(&self) -> Estado {
        Estado::de_codigo(self.estado.load(Ordering::Acquire))
    }

    /// Verdadeiro enquanto a sessão pode acessar canal.
    pub fn ativa(&self) -> bool {
        !self.revogada.load(Ordering::Acquire)
            && matches!(self.estado(), Estado::Conectado | Estado::Autenticado)
    }

    /// Conclui o handshake; só vale a partir de `Conectado`.
    pub fn autenticar(&self) -> Result<(), Erro> {
        if self.revogada.load(Ordering::Acquire) {
            return Err(Erro::SessaoRevogada);
        }
        self.estado
            .compare_exchange(CONECTADO, AUTENTICADO, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ())
            .map_err(|atual| Erro::Transicao(format!("{:?}", Estado::de_codigo(atual))))
    }

    /// Inicia o fechamento; novas operações passam a falhar.
    pub fn fechar(&self) -> Result<(), Erro> {
        self.estado
            .compare_exchange(AUTENTICADO, FECHANDO, Ordering::AcqRel, Ordering::Acquire)
            .or_else(|_| {
                self.estado.compare_exchange(
                    CONECTADO,
                    FECHANDO,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                )
            })
            .map(|_| ())
            .map_err(|atual| Erro::Transicao(format!("{:?}", Estado::de_codigo(atual))))
    }

    /// Revoga a sessão; idempotente e visível para todos os clones.
    pub fn revogar(&self) {
        self.revogada.store(true, Ordering::Release);
        self.estado.store(FECHADO, Ordering::Release);
    }

    /// Recusa a operação quando a sessão não está mais ativa.
    pub fn garantir_ativa(&self) -> Result<(), Erro> {
        if self.ativa() {
            Ok(())
        } else {
            Err(Erro::SessaoRevogada)
        }
    }

    /// Acesso a canal: a única porta que o domínio deve usar.
    pub fn acessar_canal(&self) -> Result<(), Erro> {
        self.garantir_ativa()
    }
}

/// Registro de sessões vivas, com uma por conta.
#[derive(Debug, Default)]
pub struct Registro {
    proximo: AtomicU64,
    por_conta: Mutex<HashMap<ContaId, Arc<Sessao>>>,
}

impl Registro {
    /// Registro vazio.
    pub fn novo() -> Self {
        Self::default()
    }

    /// Abre uma sessão; recusa a segunda sessão viva da mesma conta.
    pub async fn abrir(&self, conta: ContaId) -> Result<Arc<Sessao>, Erro> {
        let mut mapa = self.por_conta.lock().await;
        if let Some(existente) = mapa.get(&conta) {
            if existente.ativa() {
                return Err(Erro::SessaoDuplicada);
            }
            mapa.remove(&conta);
        }
        let id = self.proximo.fetch_add(1, Ordering::AcqRel) + 1;
        let sessao = Arc::new(Sessao::nova(id, conta));
        mapa.insert(conta, Arc::clone(&sessao));
        Ok(sessao)
    }

    /// Sessão viva da conta, se houver.
    pub async fn ativa(&self, conta: ContaId) -> Option<Arc<Sessao>> {
        let mapa = self.por_conta.lock().await;
        mapa.get(&conta).filter(|s| s.ativa()).cloned()
    }

    /// Revoga pelo id e libera a conta.
    pub async fn revogar(&self, id: SessaoId) -> Result<(), Erro> {
        let mut mapa = self.por_conta.lock().await;
        let conta = mapa
            .iter()
            .find_map(|(conta, sessao)| (sessao.id() == id).then_some(*conta))
            .ok_or(Erro::SessaoDesconhecida)?;
        let sessao = mapa.remove(&conta).ok_or(Erro::SessaoDesconhecida)?;
        sessao.revogar();
        Ok(())
    }

    /// Quantidade de sessões vivas.
    pub async fn vivas(&self) -> usize {
        let mapa = self.por_conta.lock().await;
        mapa.values().filter(|s| s.ativa()).count()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[tokio::test]
    async fn segunda_sessao_da_mesma_conta_e_recusada() {
        let registro = Registro::novo();
        let primeira = registro.abrir(7).await.unwrap();
        assert!(matches!(
            registro.abrir(7).await,
            Err(Erro::SessaoDuplicada)
        ));
        primeira.revogar();
        let segunda = registro.abrir(7).await.unwrap();
        assert_ne!(primeira.id(), segunda.id());
    }

    #[tokio::test]
    async fn sessao_revogada_nao_acessa_canal() {
        let registro = Registro::novo();
        let sessao = registro.abrir(9).await.unwrap();
        sessao.autenticar().unwrap();
        assert!(sessao.acessar_canal().is_ok());
        registro.revogar(sessao.id()).await.unwrap();
        assert!(matches!(sessao.acessar_canal(), Err(Erro::SessaoRevogada)));
        assert_eq!(registro.vivas().await, 0);
    }

    #[tokio::test]
    async fn fechamento_impede_novo_acesso() {
        let registro = Registro::novo();
        let sessao = registro.abrir(11).await.unwrap();
        sessao.autenticar().unwrap();
        sessao.fechar().unwrap();
        assert!(sessao.acessar_canal().is_err());
        assert_eq!(sessao.estado(), Estado::Fechando);
    }

    #[tokio::test]
    async fn transicao_invalida_nao_autentica_duas_vezes() {
        let registro = Registro::novo();
        let sessao = registro.abrir(13).await.unwrap();
        sessao.autenticar().unwrap();
        assert!(matches!(sessao.autenticar(), Err(Erro::Transicao(_))));
    }
}
