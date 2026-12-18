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
