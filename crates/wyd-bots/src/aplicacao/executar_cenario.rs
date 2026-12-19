//! Execução de cenário (`B3`): valida o perfil, escolhe QA, carga ou convivência
//! e usa cliente e relógio pelas portas.
//!
//! Um cenário inválido falha antes de qualquer chamada ao cliente. Os passos de
//! QA vêm de [`crate::modelo::passo`] e o veredito fica no domínio puro.

use std::sync::Arc;
use std::time::Duration;

use super::executar_carga;
use super::executar_convivencia::{self, Presenca};
use super::millis_desde;
use crate::dominio::invariantes::validar_cenario;
use crate::modelo::cenario::Cenario;
use crate::modelo::passo::{Passo, PassoQa, CENARIO_PROCESSO};
use crate::porta::cliente_jogo::PortaDeCliente;
use crate::porta::relogio::PortaDeRelogio;
use crate::reporting::{RelatorioCarga, RelatorioQa};

const PRAZO_QA: Duration = Duration::from_millis(1_000);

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

/// Executa o cenário no cliente informado.
pub fn executar(
    cenario: Cenario,
    cliente: Arc<dyn PortaDeCliente>,
    relogio: Arc<dyn PortaDeRelogio>,
) -> Result<Resultado, String> {
    validar_cenario(&cenario)?;
    match cenario {
        Cenario::QaProcesso => Ok(Resultado::Qa(executar_qa(
            cliente.as_ref(),
            relogio.as_ref(),
            &CENARIO_PROCESSO,
            PRAZO_QA,
        ))),
        Cenario::Carga(perfil) => {
            executar_carga::executar(cliente, relogio, perfil).map(Resultado::Carga)
        }
        Cenario::Convivencia {
            clientes,
            timeout_ms,
        } => Ok(Resultado::Convivencia(executar_convivencia::executar(
            cliente,
            clientes,
            Duration::from_millis(timeout_ms),
        ))),
    }
}

/// Executa o cenário de QA, parando no primeiro erro.
#[must_use]
pub fn executar_qa(
    cliente: &dyn PortaDeCliente,
    relogio: &dyn PortaDeRelogio,
    passos: &[Passo],
    timeout: Duration,
) -> RelatorioQa {
    let mut observados = Vec::with_capacity(passos.len());
    let mut falha = None;
    for passo in passos {
        let esperado = passo.expectativa().status;
        let inicio = relogio.agora();
        match cliente.status(passo.rota, timeout) {
            Ok(status) => {
                observados.push(PassoQa {
                    rota: passo.rota.to_string(),
                    esperado,
                    obtido: Some(status),
                    latencia_ms: millis_desde(inicio, relogio),
                });
                if status != esperado {
                    falha = Some(format!("{} retornou {status}", passo.rota));
                    break;
                }
            }
            Err(erro) => {
                observados.push(PassoQa {
                    rota: passo.rota.to_string(),
                    esperado,
                    obtido: None,
                    latencia_ms: millis_desde(inicio, relogio),
                });
                falha = Some(format!("{}: {erro}", passo.rota));
                break;
            }
        }
    }
    RelatorioQa {
        passos: observados,
        falha,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::cenario::PerfilCarga;
    use crate::porta::cliente_jogo::ErroHttp;
    use std::time::Instant;

    struct ClienteProibido;

    impl PortaDeCliente for ClienteProibido {
        fn status(&self, _rota: &str, _timeout: Duration) -> Result<u16, ErroHttp> {
            panic!("cliente chamado antes da validação")
        }
    }

    struct RelogioFixo(Instant);

    impl PortaDeRelogio for RelogioFixo {
        fn agora(&self) -> Instant {
            self.0
        }
    }

    fn portas() -> (Arc<dyn PortaDeCliente>, Arc<dyn PortaDeRelogio>) {
        (
            Arc::new(ClienteProibido),
            Arc::new(RelogioFixo(Instant::now())),
        )
    }

    #[test]
    fn cenario_invalido_falha_antes_do_cliente() {
        let (cliente, relogio) = portas();
        assert!(executar(
            Cenario::Convivencia {
                clientes: 0,
                timeout_ms: 1
            },
            cliente,
            relogio
        )
        .is_err());
    }

    #[test]
    fn carga_invalida_falha_na_validacao() {
        let perfil = PerfilCarga {
            conexoes: 0,
            ..PerfilCarga::referencia()
        };
        let (cliente, relogio) = portas();
        assert!(executar(Cenario::Carga(perfil), cliente, relogio).is_err());
    }
}
