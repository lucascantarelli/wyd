//! Caso de uso do cenário de login CPSock (`B5`).
//!
//! Recebe a porta do cliente CPSock e o relógio; compara o desfecho com a
//! expectativa tipada e devolve o relatório sem credenciais.

use std::time::Duration;

use crate::modelo::cenario::CenarioLogin;
use crate::porta::cliente_cpsock::{PortaDeClienteCpsock, ResultadoLogin};
use crate::porta::relogio::PortaDeRelogio;
use crate::reporting::RelatorioLogin;

use super::millis_desde;

/// Executa uma tentativa de login e avalia o desfecho esperado.
pub fn executar(
    cliente: &dyn PortaDeClienteCpsock,
    conta: &str,
    senha: &str,
    cenario: CenarioLogin,
    timeout: Duration,
    relogio: &dyn PortaDeRelogio,
) -> RelatorioLogin {
    let inicio = relogio.agora();
    match cliente.login(conta, senha, timeout) {
        Ok(resultado) => {
            let obtido_aceito = matches!(resultado, ResultadoLogin::Aceito);
            let falha = (obtido_aceito != cenario.esperado_aceito).then(|| {
                format!(
                    "login divergente: esperado {}, obtido {}",
                    if cenario.esperado_aceito {
                        "aceito"
                    } else {
                        "recusado"
                    },
                    if obtido_aceito { "aceito" } else { "recusado" }
                )
            });
            RelatorioLogin {
                esperado_aceito: cenario.esperado_aceito,
                obtido_aceito: Some(obtido_aceito),
                latencia_ms: millis_desde(inicio, relogio),
                falha,
            }
        }
        Err(erro) => RelatorioLogin {
            esperado_aceito: cenario.esperado_aceito,
            obtido_aceito: None,
            latencia_ms: millis_desde(inicio, relogio),
            falha: Some(erro),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::modelo::cenario::CenarioMovimento;
    use crate::reporting::RelatorioLogin;

    struct ClienteLogin(Result<ResultadoLogin, String>);

    impl PortaDeClienteCpsock for ClienteLogin {
        fn login(
            &self,
            _conta: &str,
            _senha: &str,
            _timeout: Duration,
        ) -> Result<ResultadoLogin, String> {
            self.0.clone()
        }

        fn mover(
            &self,
            _conta: &str,
            _senha: &str,
            _cenario: CenarioMovimento,
            _timeout: Duration,
        ) -> Result<crate::porta::cliente_cpsock::ResultadoMovimento, String> {
            panic!("mover não deve ser chamado no cenário de login")
        }
    }

    struct RelogioFixo(Instant);

    impl PortaDeRelogio for RelogioFixo {
        fn agora(&self) -> Instant {
            self.0
        }
    }

    fn rodar(cliente: &ClienteLogin, esperado_aceito: bool) -> RelatorioLogin {
        executar(
            cliente,
            "teste01",
            "segredo",
            CenarioLogin { esperado_aceito },
            Duration::from_millis(10),
            &RelogioFixo(Instant::now()),
        )
    }

    #[test]
    fn login_aceito_passa_quando_esperado_e_nao_expoe_senha() {
        let relatorio = rodar(&ClienteLogin(Ok(ResultadoLogin::Aceito)), true);
        assert!(relatorio.passou());
        assert!(!format!("{relatorio:?}").contains("segredo"));
    }

    #[test]
    fn login_recusado_passa_quando_esperado() {
        let relatorio = rodar(&ClienteLogin(Ok(ResultadoLogin::Recusado)), false);
        assert!(relatorio.passou());
        assert_eq!(relatorio.obtido_aceito, Some(false));
    }

    #[test]
    fn desfecho_divergente_e_erro_reprovam() {
        assert!(!rodar(&ClienteLogin(Ok(ResultadoLogin::Recusado)), true).passou());
        let erro = rodar(&ClienteLogin(Err(String::from("timeout"))), true);
        assert!(!erro.passou());
        assert_eq!(erro.obtido_aceito, None);
    }
}
