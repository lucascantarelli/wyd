//! Caso de uso do cenário de movimento CPSock (`B5`).
//!
//! Recebe a porta do cliente CPSock e o relógio; o adaptador faz login,
//! seleção e um passo `Action`, e este caso de uso só compara o desfecho.

use std::time::Duration;

use crate::modelo::cenario::CenarioMovimento;
use crate::porta::cliente_cpsock::{PortaDeClienteCpsock, ResultadoMovimento};
use crate::porta::relogio::PortaDeRelogio;
use crate::reporting::RelatorioMovimento;

use super::millis_desde;

/// Executa login, seleção e um passo `Action`, avaliando o desfecho esperado.
pub fn executar(
    cliente: &dyn PortaDeClienteCpsock,
    conta: &str,
    senha: &str,
    cenario: CenarioMovimento,
    timeout: Duration,
    relogio: &dyn PortaDeRelogio,
) -> RelatorioMovimento {
    let inicio = relogio.agora();
    match cliente.mover(conta, senha, cenario, timeout) {
        Ok(ResultadoMovimento::Concluido { tick, pos_x, pos_y }) => {
            let falha = if cenario.esperado_concluido {
                (tick != cenario.tick)
                    .then(|| format!("tick divergente: esperado {}, obtido {tick}", cenario.tick))
            } else {
                Some(String::from("movimento concluiu, esperado recusa"))
            };
            RelatorioMovimento {
                esperado_concluido: cenario.esperado_concluido,
                obtido_concluido: Some(true),
                tick: Some(tick),
                pos_x: Some(pos_x),
                pos_y: Some(pos_y),
                latencia_ms: millis_desde(inicio, relogio),
                falha,
            }
        }
        Ok(ResultadoMovimento::SelecaoRecusada) => RelatorioMovimento {
            esperado_concluido: cenario.esperado_concluido,
            obtido_concluido: Some(false),
            tick: None,
            pos_x: None,
            pos_y: None,
            latencia_ms: millis_desde(inicio, relogio),
            falha: cenario
                .esperado_concluido
                .then(|| String::from("seleção recusada pelo servidor")),
        },
        Err(erro) => RelatorioMovimento {
            esperado_concluido: cenario.esperado_concluido,
            obtido_concluido: None,
            tick: None,
            pos_x: None,
            pos_y: None,
            latencia_ms: millis_desde(inicio, relogio),
            falha: Some(erro),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::porta::cliente_cpsock::ResultadoLogin;

    struct ClienteMovimento(Result<ResultadoMovimento, String>);

    impl PortaDeClienteCpsock for ClienteMovimento {
        fn login(
            &self,
            _conta: &str,
            _senha: &str,
            _timeout: Duration,
        ) -> Result<ResultadoLogin, String> {
            panic!("login direto não deve ser chamado no cenário de movimento")
        }

        fn mover(
            &self,
            _conta: &str,
            _senha: &str,
            _cenario: CenarioMovimento,
            _timeout: Duration,
        ) -> Result<ResultadoMovimento, String> {
            self.0.clone()
        }
    }

    struct RelogioFixo(Instant);

    impl PortaDeRelogio for RelogioFixo {
        fn agora(&self) -> Instant {
            self.0
        }
    }

    fn cenario(esperado_concluido: bool) -> CenarioMovimento {
        CenarioMovimento {
            slot: 0,
            tick: 77,
            destino_x: 7,
            destino_y: 9,
            esperado_concluido,
        }
    }

    fn rodar(
        resultado: Result<ResultadoMovimento, String>,
        esperado_concluido: bool,
    ) -> RelatorioMovimento {
        executar(
            &ClienteMovimento(resultado),
            "teste01",
            "segredo",
            cenario(esperado_concluido),
            Duration::from_millis(10),
            &RelogioFixo(Instant::now()),
        )
    }

    #[test]
    fn movimento_concluido_exige_tick_ecoado() {
        let ok = ResultadoMovimento::Concluido {
            tick: 77,
            pos_x: 9,
            pos_y: 8,
        };
        let relatorio = rodar(Ok(ok), true);
        assert!(relatorio.passou());
        assert_eq!(relatorio.pos_x, Some(9));
        assert!(!format!("{relatorio:?}").contains("segredo"));
        let divergente = rodar(
            Ok(ResultadoMovimento::Concluido {
                tick: 78,
                pos_x: 9,
                pos_y: 8,
            }),
            true,
        );
        assert!(!divergente.passou());
    }

    #[test]
    fn recusa_de_selecao_passa_quando_esperada() {
        let recusa = rodar(Ok(ResultadoMovimento::SelecaoRecusada), false);
        assert!(recusa.passou());
        assert_eq!(recusa.obtido_concluido, Some(false));
        assert!(!rodar(Ok(ResultadoMovimento::SelecaoRecusada), true).passou());
    }

    #[test]
    fn erro_reprova_sem_posicao() {
        let erro = rodar(Err(String::from("timeout")), true);
        assert!(!erro.passou());
        assert_eq!(erro.obtido_concluido, None);
        assert_eq!(erro.tick, None);
    }
}
