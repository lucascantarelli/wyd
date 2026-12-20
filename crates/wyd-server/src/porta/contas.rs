//! Porta da fonte de contas do login.
//!
//! A aplicação só recebe o login já conferido; hash e formato do arquivo ficam no adaptador.

use crate::dominio::login::Recusa;
use crate::dominio::pin::{ErroPin, ResultadoPin};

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

/// Fonte de contas consultada pelo caso de uso de autenticação e pelo PIN.
pub trait FonteContas: Send + Sync {
    /// Confere login e senha; a senha vem do fio e não é guardada nem logada.
    ///
    /// # Errors
    ///
    /// [`Recusa`] quando a conta não existe ou a senha não confere.
    fn conferir(&self, login: &str, senha: &[u8]) -> Result<ContaAutenticada, Recusa>;

    /// Informa se a conta já tem PIN numérico cadastrado.
    fn pin_configurado(&self, login: &str) -> bool;

    /// Confere o PIN; conta sem PIN cadastra o primeiro valor.
    ///
    /// # Errors
    ///
    /// [`ErroPin`] quando o formato é inválido, o PIN não confere ou está bloqueado.
    fn conferir_pin(&self, login: &str, digitos: &[u8]) -> Result<ResultadoPin, ErroPin>;

    /// Grava um PIN novo; a chamada só vale depois de `conferir_pin` aceitar o atual.
    ///
    /// # Errors
    ///
    /// [`ErroPin`] quando o formato é inválido ou a conta não existe.
    fn alterar_pin(&self, login: &str, novo: &[u8]) -> Result<ResultadoPin, ErroPin>;

    /// Quantas contas a fonte carregou (usado no log de subida do listener).
    fn total(&self) -> usize;
}
