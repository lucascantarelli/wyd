//! Executor de cenário (`RF-BOT-001`): valida o perfil e escolhe QA, carga ou convivência.
//!
//! O executor não abre socket por conta própria; cada bot é dono do seu protocolo. Um
//! cenário inválido falha antes de qualquer conexão, para não medir um ambiente errado.
//! Tipo e validação pura vivem em [`crate::modelo::cenario`] e
//! [`crate::dominio::invariantes`].

use std::time::Duration;

use crate::coexistence_bot::{self, Presenca};
use crate::config::Alvo;
use crate::dominio::invariantes::validar_cenario;
use crate::load_bot;
pub use crate::modelo::cenario::Cenario;
use crate::qa_bot::{self, CENARIO_PROCESSO};
use crate::reporting::{RelatorioCarga, RelatorioQa};

/// Resultado de um cenário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resultado {
    /// QA de processo.
    Qa(RelatorioQa),
    /// Carga.
    Carga(RelatorioCarga),
    /// Convivência.
    Convivencia(Presenca),
}

/// Executa o cenário no alvo.
pub fn executar(cenario: Cenario, alvo: Alvo) -> Result<Resultado, String> {
    validar_cenario(&cenario)?;
    match cenario {
        Cenario::QaProcesso => Ok(Resultado::Qa(qa_bot::executar(
            alvo,
            &CENARIO_PROCESSO,
            Duration::from_millis(1_000),
        ))),
        Cenario::Carga(perfil) => load_bot::executar(alvo, perfil).map(Resultado::Carga),
        Cenario::Convivencia {
            clientes,
            timeout_ms,
        } => Ok(Resultado::Convivencia(coexistence_bot::executar(
            alvo,
            clientes,
            Duration::from_millis(timeout_ms),
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PerfilCarga;

    #[test]
    fn cenario_invalido_falha_antes_do_socket() {
        let alvo = Alvo::local();
        assert!(executar(
            Cenario::Convivencia {
                clientes: 0,
                timeout_ms: 1
            },
            alvo
        )
        .is_err());
    }

    #[test]
    fn carga_invalida_falha_na_validacao() {
        let perfil = PerfilCarga {
            conexoes: 0,
            ..PerfilCarga::referencia()
        };
        assert!(executar(Cenario::Carga(perfil), Alvo::local()).is_err());
    }
}
