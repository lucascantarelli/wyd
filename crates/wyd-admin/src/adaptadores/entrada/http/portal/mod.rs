//! Rotas do gateway do portal (`G2`/`G4`/`G5`).
//!
//! O caminho já chega tipado em [`RecursoPortal`]; cada módulo trata a sua família e responde no
//! envelope `{"data": …}` (leitura) ou num objeto enxuto (escrita).

use super::requisicao::obter_corpo;
use super::resposta::{erro_contrato, Resposta};
use crate::bootstrap::banco::Banco;
use crate::dominio::portal::corpo::Corpo;
use crate::dominio::portal::erro::ErroPortal;
use crate::dominio::portal::rota::RecursoPortal;
use serde_json::{json, Value};

mod cms;
mod mercado;
mod painel;
mod pessoa;

/// Atende a rota.
pub(super) async fn tratar(
    recurso: &RecursoPortal,
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let resposta = match recurso {
        RecursoPortal::PessoaCriar
        | RecursoPortal::PessoaPorEmail
        | RecursoPortal::LoginFalhou(_)
        | RecursoPortal::LoginAceito(_)
        | RecursoPortal::ContaDaPessoa(_)
        | RecursoPortal::Contas(_)
        | RecursoPortal::Consentimentos(_)
        | RecursoPortal::Consentir(_)
        | RecursoPortal::Autenticador(_)
        | RecursoPortal::PassoAutenticador(_)
        | RecursoPortal::Tentativa
        | RecursoPortal::VerificarEmail
        | RecursoPortal::PedirReset
        | RecursoPortal::ConsumirReset => {
            pessoa::tratar(recurso, requisicao, caminho, trace, banco).await
        }
        RecursoPortal::Noticias
        | RecursoPortal::Noticia(_)
        | RecursoPortal::Guias
        | RecursoPortal::Guia(_)
        | RecursoPortal::Lancamentos
        | RecursoPortal::PublicarLancamento => cms::tratar(recurso, requisicao, trace, banco).await,
        RecursoPortal::Canais
        | RecursoPortal::Canal { .. }
        | RecursoPortal::Auditoria
        | RecursoPortal::Revisoes
        | RecursoPortal::ContasJogo
        | RecursoPortal::ContaJogo(_)
        | RecursoPortal::Personagens
        | RecursoPortal::Economia
        | RecursoPortal::Painel => painel::tratar(recurso, caminho, trace, banco).await,
        _ => mercado::tratar(recurso, requisicao, caminho, trace, banco).await,
    };
    resposta.unwrap_or_else(|| erro_contrato(&ErroPortal::Ausente, trace))
}

/// Envelope de leitura: `{"data": …}`.
fn dados(valor: Value) -> Resposta {
    Resposta::nova(200, json!({ "data": valor }).to_string())
}

/// Corpo JSON da requisição.
fn corpo(requisicao: &str, trace: &str) -> Result<Corpo, Resposta> {
    Corpo::ler(obter_corpo(requisicao)).map_err(|erro| erro_contrato(&erro, trace))
}

/// Um parâmetro da consulta, com `%XX` e `+` decodificados.
fn parametro(consulta: &str, nome: &str) -> Option<String> {
    consulta.split('&').find_map(|par| {
        let (chave, valor) = par.split_once('=')?;
        (chave == nome).then(|| decodificar(valor))
    })
}

/// Decodifica uma consulta no formato `application/x-www-form-urlencoded`.
fn decodificar(valor: &str) -> String {
    let bytes = valor.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                    .ok()
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok());
                match hex {
                    Some(byte) => {
                        saida.push(byte);
                        i += 3;
                    }
                    None => {
                        saida.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b'+' => {
                saida.push(b' ');
                i += 1;
            }
            byte => {
                saida.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&saida).into_owned()
}

/// Responde com o erro do contrato.
fn falha(erro: ErroPortal, trace: &str) -> Resposta {
    erro_contrato(&erro, trace)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn parametro_le_so_a_chave_pedida() {
        assert_eq!(
            parametro("email=ana%40wyd.dev&limit=5", "email"),
            Some("ana@wyd.dev".to_string())
        );
        assert_eq!(parametro("email=x", "limite"), None);
    }

    #[test]
    fn decodificar_aceita_percentual_e_mais() {
        assert_eq!(decodificar("a%2Bb+c"), "a+b c");
        assert_eq!(decodificar("100%"), "100%");
    }
}
