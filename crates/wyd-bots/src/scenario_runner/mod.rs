//! Executor de cenário (`RF-BOT-001`): valida o perfil e escolhe QA, carga ou convivência.
//!
//! O executor não abre socket por conta própria; cada bot é dono do seu protocolo. Um
//! cenário inválido falha antes de qualquer conexão, para não medir um ambiente errado.

use std::time::Duration;

use crate::coexistence_bot::{self, Presenca};
use crate::config::{Alvo, PerfilCarga};
use crate::load_bot;
use crate::qa_bot::{self, CENARIO_PROCESSO};
use crate::reporting::{RelatorioCarga, RelatorioQa};

/// Cenário disponível.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cenario {
    /// Prontidão do processo (`/health`, `/ready`).
    QaProcesso,
    /// Carga concorrente.
    Carga(PerfilCarga),
    /// Convivência simultânea.
    Convivencia {
        /// Clientes.
        clientes: usize,
        /// Timeout.
        timeout_ms: u64,
    },
}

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
        } => {
            if clientes == 0 || timeout_ms == 0 {
                return Err("convivência exige clientes e timeout positivos".to_string());
            }
            Ok(Resultado::Convivencia(coexistence_bot::executar(
                alvo,
                clientes,
                Duration::from_millis(timeout_ms),
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
