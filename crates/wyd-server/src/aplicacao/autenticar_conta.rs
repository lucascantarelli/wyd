//! Caso de uso de autenticação da conta pelo login CPSock.
//!
//! Ordena o gate de versão, a consulta à fonte de contas e a abertura da sessão; a resposta de
//! fio fica no adaptador.

use std::fmt;

use crate::dominio::login::{validar_versao, Desfecho, VersaoForaDoGate};
use crate::dominio::sessao::{ErroSessao, Sessao};
use crate::porta::contas::FonteContas;

/// Pedido de login já decodificado da camada de fio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoLogin<'a> {
    /// Login declarado pelo cliente.
    pub conta: &'a str,
    /// Senha como veio no payload, com os `NUL` de preenchimento.
    pub senha: &'a [u8],
    /// Versão declarada pelo cliente no `_MSG_AccountLogin`.
    pub client_version: i32,
}

/// Falha anterior à resposta de credencial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroAutenticacao {
    /// Versão declarada fora do gate do protocolo.
    Versao(VersaoForaDoGate),
    /// Sessão não pôde ser aberta para a conta autenticada.
    Sessao(ErroSessao),
}

impl fmt::Display for ErroAutenticacao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Versao(erro) => write!(f, "{erro}"),
            Self::Sessao(erro) => write!(f, "sessão: {erro}"),
        }
    }
}

impl std::error::Error for ErroAutenticacao {}

/// Executa a autenticação de uma conta com a fonte injetada.
///
/// O gate de versão vem antes da consulta à fonte: versão inválida não toca conta nem sessão.
///
/// # Errors
///
/// [`ErroAutenticacao::Versao`] quando a versão não confere com o gate e
/// [`ErroAutenticacao::Sessao`] quando a conta aceita tem login vazio.
pub fn executar(
    contas: &dyn FonteContas,
    pedido: PedidoLogin<'_>,
    versao_esperada: u16,
) -> Result<Desfecho, ErroAutenticacao> {
    validar_versao(pedido.client_version, versao_esperada).map_err(ErroAutenticacao::Versao)?;
    match contas.conferir(pedido.conta, pedido.senha) {
        Ok(conta) => {
            let sessao = Sessao::nova(conta.login().to_owned(), pedido.client_version)
                .map_err(ErroAutenticacao::Sessao)?;
            Ok(Desfecho::Aceita { sessao })
        }
        Err(motivo) => Ok(Desfecho::Recusada {
            login: pedido.conta.to_owned(),
            motivo,
        }),
    }
}

#[cfg(test)]
mod testes {
    use std::sync::Mutex;

    use super::*;
    use crate::dominio::login::Recusa;
    use crate::dominio::pin::{ErroPin, ResultadoPin};
    use crate::porta::contas::ContaAutenticada;

    struct FonteFalsa {
        resultado: Result<String, Recusa>,
        chamadas: Mutex<Vec<(String, Vec<u8>)>>,
    }

    impl FonteFalsa {
        fn nova(resultado: Result<&str, Recusa>) -> Self {
            Self {
                resultado: resultado.map(str::to_string),
                chamadas: Mutex::new(Vec::new()),
            }
        }

        fn chamadas(&self) -> Vec<(String, Vec<u8>)> {
            self.chamadas
                .lock()
                .map(|guardadas| guardadas.clone())
                .unwrap_or_default()
        }
    }

    impl FonteContas for FonteFalsa {
        fn conferir(&self, login: &str, senha: &[u8]) -> Result<ContaAutenticada, Recusa> {
            if let Ok(mut chamadas) = self.chamadas.lock() {
                chamadas.push((login.to_string(), senha.to_vec()));
            }
            self.resultado.clone().map(ContaAutenticada::nova)
        }

        fn pin_configurado(&self, _login: &str) -> bool {
            false
        }

        fn conferir_pin(&self, _login: &str, _digitos: &[u8]) -> Result<ResultadoPin, ErroPin> {
            Err(ErroPin::Incorreto)
        }

        fn alterar_pin(&self, _login: &str, _novo: &[u8]) -> Result<ResultadoPin, ErroPin> {
            Err(ErroPin::Incorreto)
        }

        fn total(&self) -> usize {
            1
        }
    }

    fn pedido<'a>(conta: &'a str, senha: &'a [u8], versao: i32) -> PedidoLogin<'a> {
        PedidoLogin {
            conta,
            senha,
            client_version: versao,
        }
    }

    #[test]
    fn credencial_aceita_abre_sessao_e_consulta_a_fonte() {
        let fonte = FonteFalsa::nova(Ok("teste01"));
        let desfecho =
            executar(&fonte, pedido("TESTE01", b"teste1234\0", 12000), 12000).expect("autentica");
        match desfecho {
            Desfecho::Aceita { sessao } => {
                assert_eq!(sessao.login(), "teste01");
                assert_eq!(sessao.client_version(), 12000);
            }
            outro => panic!("desfecho inesperado: {outro:?}"),
        }
        assert_eq!(
            fonte.chamadas(),
            vec![(String::from("TESTE01"), b"teste1234\0".to_vec())]
        );
    }

    #[test]
    fn recusa_de_credencial_volta_para_a_borda_com_motivo() {
        let senha = FonteFalsa::nova(Err(Recusa::SenhaIncorreta));
        assert_eq!(
            executar(&senha, pedido("teste01", b"errada\0", 12000), 12000),
            Ok(Desfecho::Recusada {
                login: String::from("teste01"),
                motivo: Recusa::SenhaIncorreta,
            })
        );

        let conta = FonteFalsa::nova(Err(Recusa::ContaDesconhecida));
        assert_eq!(
            executar(&conta, pedido("naoexiste", b"teste1234\0", 12000), 12000),
            Ok(Desfecho::Recusada {
                login: String::from("naoexiste"),
                motivo: Recusa::ContaDesconhecida,
            })
        );
    }

    #[test]
    fn versao_fora_do_gate_falha_antes_de_consultar_conta() {
        let fonte = FonteFalsa::nova(Ok("teste01"));
        let erro = executar(&fonte, pedido("teste01", b"teste1234\0", 11999), 12000)
            .expect_err("versão fora do gate");
        assert_eq!(
            erro,
            ErroAutenticacao::Versao(VersaoForaDoGate {
                recebida: 11999,
                esperada: 12000,
            })
        );
        assert!(fonte.chamadas().is_empty());
    }

    #[test]
    fn conta_aceita_com_login_vazio_falha_ao_abrir_sessao() {
        let fonte = FonteFalsa::nova(Ok("   "));
        let erro =
            executar(&fonte, pedido("", b"teste1234\0", 12000), 12000).expect_err("login vazio");
        assert_eq!(erro, ErroAutenticacao::Sessao(ErroSessao::LoginVazio));
        assert_eq!(erro.to_string(), "sessão: login vazio");
    }
}
