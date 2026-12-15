//! API assíncrona de sessão sobre o domínio puro (`N2`).
//!
//! A regra de sessão única vive em [`crate::dominio::sessao`], sem Tokio nem socket.
//! Este módulo mantém a API assíncrona histórica e reexporta os tipos públicos, para que
//! `wyd-server` e os testes continuem usando o mesmo contrato.

use std::sync::Arc;

use crate::dominio::sessao::Registro as RegistroPuro;
pub use crate::dominio::sessao::{Estado, Sessao};
use crate::error::Erro;
pub use crate::modelo::identidade::{ContaId, SessaoId};

/// Registro de sessões vivas, com uma por conta.
#[derive(Debug, Default)]
pub struct Registro {
    inner: RegistroPuro,
}

impl Registro {
    /// Registro vazio.
    pub fn novo() -> Self {
        Self::default()
    }

    /// Abre uma sessão; recusa a segunda sessão viva da mesma conta.
    pub async fn abrir(&self, conta: ContaId) -> Result<Arc<Sessao>, Erro> {
        self.inner.abrir(conta)
    }

    /// Sessão viva da conta, se houver.
    pub async fn ativa(&self, conta: ContaId) -> Option<Arc<Sessao>> {
        self.inner.ativa(conta)
    }

    /// Revoga pelo id e libera a conta.
    pub async fn revogar(&self, id: SessaoId) -> Result<(), Erro> {
        self.inner.revogar(id)
    }

    /// Quantidade de sessões vivas.
    pub async fn vivas(&self) -> usize {
        self.inner.vivas()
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
