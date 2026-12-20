//! Caso de uso do `_MSG_AccountSecure` (`0x0FDE`): valida, cadastra ou troca o PIN.
//!
//! A borda CPSock decodifica o payload e envia as respostas; aqui ficam só a ordem
//! das tentativas, a troca real do cliente 7662 (`change_numeric=0` confere o PIN
//! atual e marca a conexão; `change_numeric=1` grava o PIN novo depois disso) e a
//! regra de nunca logar o valor do PIN.

use crate::dominio::pin::{ErroPin, ResultadoPin};
use crate::porta::contas::FonteContas;

/// Pedido de PIN já decodificado do fio.
#[derive(Debug, Clone, Copy)]
pub struct PedidoPin<'a> {
    /// Conta autenticada na conexão.
    pub conta: &'a str,
    /// Bytes do `numeric_token[6]`, com o padding NUL.
    pub digitos: &'a [u8],
    /// Campo `change_numeric`: 0 confere/cadastra; 1 grava o PIN novo após a conferência.
    pub troca: i32,
}

/// Decisão do caso de uso para a borda escrever a resposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesfechoPin {
    /// PIN aceito: a borda responde `AccountSecure` e mantém o estado verificado na conexão.
    Aceito {
        /// O que aconteceu na fonte de contas.
        resultado: ResultadoPin,
    },
    /// PIN recusado; a borda responde `AccountSecureFail` e fecha sem sessão.
    Recusado(ErroPin),
}

/// Executa a verificação, o cadastro inicial ou a troca do PIN.
///
/// `verificado` é o estado da conexão: só o `change_numeric=0` aceito o ativa e
/// o `change_numeric=1` só altera o hash quando ele está ativo na mesma conexão.
pub fn executar(
    contas: &dyn FonteContas,
    pedido: PedidoPin<'_>,
    verificado: &mut bool,
) -> DesfechoPin {
    match pedido.troca {
        0 => match contas.conferir_pin(pedido.conta, pedido.digitos) {
            Ok(resultado) => {
                *verificado = true;
                DesfechoPin::Aceito { resultado }
            }
            Err(erro) => {
                *verificado = false;
                DesfechoPin::Recusado(erro)
            }
        },
        1 if *verificado => match contas.alterar_pin(pedido.conta, pedido.digitos) {
            Ok(resultado) => DesfechoPin::Aceito { resultado },
            Err(erro) => {
                *verificado = false;
                DesfechoPin::Recusado(erro)
            }
        },
        _ => DesfechoPin::Recusado(ErroPin::TrocaNaoArmada),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dominio::login::Recusa;
    use crate::porta::contas::ContaAutenticada;
    use std::sync::Mutex;

    struct FonteFalsa {
        conferir: Result<ResultadoPin, ErroPin>,
        alterar: Result<ResultadoPin, ErroPin>,
        chamadas: Mutex<Vec<(&'static str, Vec<u8>)>>,
    }

    impl FonteFalsa {
        fn nova(conferir: Result<ResultadoPin, ErroPin>) -> Self {
            Self {
                conferir,
                alterar: Ok(ResultadoPin::Alterado),
                chamadas: Mutex::new(Vec::new()),
            }
        }

        fn chamadas(&self) -> Vec<(&'static str, Vec<u8>)> {
            self.chamadas
                .lock()
                .map(|lista| lista.clone())
                .unwrap_or_default()
        }
    }

    impl FonteContas for FonteFalsa {
        fn conferir(&self, _login: &str, _senha: &[u8]) -> Result<ContaAutenticada, Recusa> {
            Err(Recusa::SenhaIncorreta)
        }

        fn pin_configurado(&self, _login: &str) -> bool {
            true
        }

        fn conferir_pin(&self, _login: &str, digitos: &[u8]) -> Result<ResultadoPin, ErroPin> {
            self.chamadas
                .lock()
                .map(|mut lista| lista.push(("conferir", digitos.to_vec())))
                .ok();
            self.conferir
        }

        fn alterar_pin(&self, _login: &str, novo: &[u8]) -> Result<ResultadoPin, ErroPin> {
            self.chamadas
                .lock()
                .map(|mut lista| lista.push(("alterar", novo.to_vec())))
                .ok();
            self.alterar
        }

        fn total(&self) -> usize {
            1
        }
    }

    fn pedido<'a>(digitos: &'a [u8], troca: i32) -> PedidoPin<'a> {
        PedidoPin {
            conta: "teste01",
            digitos,
            troca,
        }
    }

    #[test]
    fn pin_normal_aceito_marca_verificado_e_recusa_desmarca() {
        let mut verificado = false;
        let fonte = FonteFalsa::nova(Ok(ResultadoPin::Conferido));
        assert_eq!(
            executar(&fonte, pedido(b"4321", 0), &mut verificado),
            DesfechoPin::Aceito {
                resultado: ResultadoPin::Conferido
            }
        );
        assert!(verificado);

        let fonte = FonteFalsa::nova(Err(ErroPin::Incorreto));
        assert_eq!(
            executar(&fonte, pedido(b"0000", 0), &mut verificado),
            DesfechoPin::Recusado(ErroPin::Incorreto)
        );
        assert!(!verificado);
    }

    #[test]
    fn troca_exige_verificacao_na_mesma_conexao_e_grava_pin_novo() {
        let fonte = FonteFalsa::nova(Ok(ResultadoPin::Conferido));
        let mut verificado = false;
        assert_eq!(
            executar(&fonte, pedido(b"5678", 1), &mut verificado),
            DesfechoPin::Recusado(ErroPin::TrocaNaoArmada)
        );
        assert!(!verificado);
        assert_eq!(fonte.chamadas(), Vec::new());
        assert_eq!(
            executar(&fonte, pedido(b"4321", 0), &mut verificado),
            DesfechoPin::Aceito {
                resultado: ResultadoPin::Conferido
            }
        );
        assert!(verificado);
        assert_eq!(
            executar(&fonte, pedido(b"5678", 1), &mut verificado),
            DesfechoPin::Aceito {
                resultado: ResultadoPin::Alterado
            }
        );
        assert!(verificado);
        assert_eq!(
            fonte.chamadas(),
            vec![
                ("conferir", b"4321".to_vec()),
                ("alterar", b"5678".to_vec())
            ]
        );
    }

    #[test]
    fn cadastro_na_primeira_entrada_marca_verificado_sem_alterar() {
        let fonte = FonteFalsa::nova(Ok(ResultadoPin::Cadastrado));
        let mut verificado = false;
        assert_eq!(
            executar(&fonte, pedido(b"9876", 0), &mut verificado),
            DesfechoPin::Aceito {
                resultado: ResultadoPin::Cadastrado
            }
        );
        assert!(verificado);
        assert_eq!(fonte.chamadas(), vec![("conferir", b"9876".to_vec())]);
    }
}
