//! Porta da fonte de contas do login.
//!
//! A aplicação só recebe o login já conferido; hash e formato do arquivo ficam no adaptador.

use crate::dominio::login::Recusa;

/// Conta que passou pela verificação de credencial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContaAutenticada {
    login: String,
}

impl ContaAutenticada {
    /// Guarda o login como veio da fonte de contas.
    #[must_use]
    pub fn nova(login: impl Into<String>) -> Self {
        Self {
            login: login.into(),
        }
    }

    /// Login da conta autenticada.
    #[must_use]
    pub fn login(&self) -> &str {
        &self.login
    }
}

/// Fonte de contas consultada pelo caso de uso de autenticação.
pub trait FonteContas: Send + Sync {
    /// Confere login e senha; a senha vem do fio e não é guardada nem logada.
    ///
    /// # Errors
    ///
    /// [`Recusa`] quando a conta não existe ou a senha não confere.
    fn conferir(&self, login: &str, senha: &[u8]) -> Result<ContaAutenticada, Recusa>;

    /// Quantas contas a fonte carregou (usado no log de subida do listener).
    fn total(&self) -> usize;
}
