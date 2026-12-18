//! Admissão de conexão por IP e por shard (`RF-NET-005`, `Q-NET-1 = A`, `N3`).
//!
//! O controle é thread-safe, usa o registro puro de `dominio::taxa` e devolve uma
//! permissão que libera a vaga ao ser descartada. A recusa sempre carrega o motivo.

use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};

use crate::dominio::taxa::RegistroDeConexoes;
use crate::error::Erro;
use crate::modelo::perfil::PerfilDeRede;
use crate::porta::metricas::Metricas;

/// Coordena o teto por IP e o teto total do shard.
#[derive(Debug)]
pub struct ControleDeConexoes {
    registro: Mutex<RegistroDeConexoes>,
    metricas: Arc<dyn Metricas>,
}

impl ControleDeConexoes {
    /// Cria o controle a partir do perfil e das métricas do chamador.
    pub fn novo(perfil: &PerfilDeRede, metricas: Arc<dyn Metricas>) -> Result<Arc<Self>, Erro> {
        perfil.validar()?;
        let registro =
            RegistroDeConexoes::novo(perfil.max_conexoes_por_ip, perfil.max_conexoes_por_shard)?;
        Ok(Arc::new(Self {
            registro: Mutex::new(registro),
            metricas,
        }))
    }

    /// Admite uma conexão do IP ou registra e devolve a recusa tipada.
    pub fn abrir(self: &Arc<Self>, ip: IpAddr) -> Result<PermissaoDeConexao, Erro> {
        let resultado = self
            .registro
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .abrir(ip);
        match resultado {
            Ok(()) => {
                self.metricas.conexao_aberta();
                Ok(PermissaoDeConexao {
                    controle: Arc::clone(self),
                    ip,
                })
            }
            Err(erro) => {
                if let Some(motivo) = erro.motivo() {
                    self.metricas.recusa(motivo);
                }
                Err(erro)
            }
        }
    }

    /// Conexões abertas do IP.
    #[must_use]
    pub fn abertas(&self, ip: IpAddr) -> usize {
        self.registro
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .abertas(ip)
    }

    /// Conexões abertas no shard.
    #[must_use]
    pub fn total(&self) -> usize {
        self.registro
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .total()
    }
}

/// Função de admissão do caso de uso.
pub fn aceitar(controle: &Arc<ControleDeConexoes>, ip: IpAddr) -> Result<PermissaoDeConexao, Erro> {
    controle.abrir(ip)
}

/// Vaga ocupada por uma conexão; libera no `Drop`, inclusive em erro ou pânico.
#[derive(Debug)]
#[must_use = "a permissão precisa ficar viva enquanto a conexão existir"]
pub struct PermissaoDeConexao {
    controle: Arc<ControleDeConexoes>,
    ip: IpAddr,
}

impl Drop for PermissaoDeConexao {
    fn drop(&mut self) {
        self.controle
            .registro
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .fechar(self.ip);
        self.controle.metricas.conexao_fechada();
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::error::MotivoDeRecusa;
    use crate::observability::Metricas;

    fn perfil(por_ip: usize, total: usize) -> PerfilDeRede {
        PerfilDeRede {
            max_conexoes_por_ip: por_ip,
            max_conexoes_por_shard: total,
            ..PerfilDeRede::medido()
        }
    }

    fn ip(texto: &str) -> IpAddr {
        texto.parse().unwrap()
    }

    #[test]
    fn recusa_por_ip_e_por_capacidade_com_motivo_e_metrica() {
        let metricas = Arc::new(Metricas::novas());
        let por_ip = perfil(2, 3);
        let controle = ControleDeConexoes::novo(&por_ip, metricas.clone()).unwrap();
        let a = controle.abrir(ip("127.0.0.1")).unwrap();
        let _b = controle.abrir(ip("127.0.0.1")).unwrap();
        let erro = controle.abrir(ip("127.0.0.1")).expect_err("teto por IP");
        assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TooManyPerIp));
        let _c = controle.abrir(ip("127.0.0.2")).unwrap();
        let erro = controle.abrir(ip("127.0.0.3")).expect_err("teto total");
        assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TooManyTotal));
        assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 1);
        assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 1);
        drop(a);
        let _ = controle.abrir(ip("127.0.0.3")).unwrap();
    }
}
