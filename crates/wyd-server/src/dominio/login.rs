//! Regras puras do login CPSock: gate de versão, normalização de conta e resultado.

use std::fmt;

use super::sessao::Sessao;

/// Motivo estável da recusa de credencial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recusa {
    /// Não existe conta com esse login.
    ContaDesconhecida,
    /// A conta existe e a senha não confere.
    SenhaIncorreta,
    /// O login trouxe um token de troca de canal inválido, expirado ou repetido.
    TrocaInvalida,
    /// O PIN numérico não confere ou chegou fora da política.
    PinIncorreto,
    /// O PIN está bloqueado por excesso de tentativas.
    PinBloqueado,
}

impl Recusa {
    /// Rótulo estável para o log (`reason=`).
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::ContaDesconhecida => "conta_inexistente",
            Self::SenhaIncorreta => "senha_incorreta",
            Self::TrocaInvalida => "troca_invalida",
            Self::PinIncorreto => "pin_incorreto",
            Self::PinBloqueado => "pin_bloqueado",
        }
    }
}

/// Versão de cliente fora do gate do protocolo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersaoForaDoGate {
    /// Versão declarada no `_MSG_AccountLogin`.
    pub recebida: i32,
    /// Versão esperada pelo gate.
    pub esperada: u16,
}

impl fmt::Display for VersaoForaDoGate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "versão {} fora do gate (esperado {})",
            self.recebida, self.esperada
        )
    }
}

impl std::error::Error for VersaoForaDoGate {}

/// Confere a versão declarada pelo cliente contra a versão do gate.
///
/// # Errors
///
/// [`VersaoForaDoGate`] quando a versão recebida difere da esperada.
pub fn validar_versao(recebida: i32, esperada: u16) -> Result<(), VersaoForaDoGate> {
    if recebida == i32::from(esperada) {
        Ok(())
    } else {
        Err(VersaoForaDoGate { recebida, esperada })
    }
}

/// Normaliza login como o `login_fold` do banco: minúsculas e sem espaços nas pontas.
#[must_use]
pub fn normalizar_login(login: &str) -> String {
    login.trim().to_lowercase()
}

/// Como a conexão terminou (para log e para teste).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Desfecho {
    /// Credencial aceita: `_MSG_CNFAccountLogin` enviado.
    Aceita {
        /// Sessão aberta para a conta autenticada.
        sessao: Sessao,
    },
    /// Credencial recusada: `_MSG_AlreadyPlaying` enviado e conexão mantida na janela de erro.
    Recusada {
        /// Login que o cliente mandou.
        login: String,
        /// Motivo estável da recusa.
        motivo: Recusa,
    },
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_versao_do_gate_e_recusa_a_diferente() {
        assert!(validar_versao(12000, 12000).is_ok());
        let erro = validar_versao(11999, 12000).expect_err("fora do gate");
        assert_eq!(erro.recebida, 11999);
        assert_eq!(erro.esperada, 12000);
        assert_eq!(
            erro.to_string(),
            "versão 11999 fora do gate (esperado 12000)"
        );
    }

    #[test]
    fn normaliza_login_como_o_banco() {
        assert_eq!(normalizar_login("  TESTE01 "), "teste01");
        assert_eq!(normalizar_login(""), "");
    }

    #[test]
    fn rotulos_de_recusa_sao_estaveis() {
        assert_eq!(Recusa::ContaDesconhecida.como_str(), "conta_inexistente");
        assert_eq!(Recusa::SenhaIncorreta.como_str(), "senha_incorreta");
        assert_eq!(Recusa::PinIncorreto.como_str(), "pin_incorreto");
        assert_eq!(Recusa::PinBloqueado.como_str(), "pin_bloqueado");
    }

    #[test]
    fn desfecho_aceito_carrega_a_sessao_e_recusado_o_motivo() {
        let sessao = Sessao::nova("teste01", 12000).expect("sessão");
        let aceito = Desfecho::Aceita { sessao };
        assert!(matches!(aceito, Desfecho::Aceita { .. }));
        let recusado = Desfecho::Recusada {
            login: String::from("naoexiste"),
            motivo: Recusa::ContaDesconhecida,
        };
        assert_eq!(
            recusado,
            Desfecho::Recusada {
                login: String::from("naoexiste"),
                motivo: Recusa::ContaDesconhecida,
            }
        );
    }
}
