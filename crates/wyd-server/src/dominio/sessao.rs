//! Sessão autenticada do login CPSock, sem rede nem persistência.

use std::fmt;

/// Falha ao abrir a sessão de login.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroSessao {
    /// O login está vazio ou só tem espaços.
    LoginVazio,
}

impl fmt::Display for ErroSessao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LoginVazio => write!(f, "login vazio"),
        }
    }
}

impl std::error::Error for ErroSessao {}

/// Sessão aberta depois de credencial aceita e versão aprovada pelo gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sessao {
    login: String,
    client_version: i32,
}

impl Sessao {
    /// Abre a sessão preservando o login como veio da fonte de contas.
    ///
    /// # Errors
    ///
    /// [`ErroSessao::LoginVazio`] quando o login não tem nenhum caractere visível.
    pub fn nova(login: impl Into<String>, client_version: i32) -> Result<Self, ErroSessao> {
        let login = login.into();
        if login.trim().is_empty() {
            return Err(ErroSessao::LoginVazio);
        }
        Ok(Self {
            login,
            client_version,
        })
    }

    /// Login normalizado na fonte de contas.
    #[must_use]
    pub fn login(&self) -> &str {
        &self.login
    }

    /// Versão declarada pelo cliente no `_MSG_AccountLogin` e aceita pelo gate.
    #[must_use]
    pub fn client_version(&self) -> i32 {
        self.client_version
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn abre_sessao_com_login_e_versao_do_cliente() {
        let sessao = Sessao::nova("teste01", 12000).expect("sessão");
        assert_eq!(sessao.login(), "teste01");
        assert_eq!(sessao.client_version(), 12000);
    }

    #[test]
    fn recusa_login_vazio_ou_so_espacos() {
        assert_eq!(Sessao::nova("", 12000), Err(ErroSessao::LoginVazio));
        assert_eq!(Sessao::nova("   ", 12000), Err(ErroSessao::LoginVazio));
        assert_eq!(ErroSessao::LoginVazio.to_string(), "login vazio");
    }
}
