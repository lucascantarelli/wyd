//! Apoio da seleção: recusa tipada e coerção de coordenada.

use wyd_core::modelo::id::SessionId;

use super::super::conexao::Escritor;
use super::super::resposta;
use super::super::servidor::log;
use super::super::Erro;

pub(crate) fn client_id(session_id: SessionId) -> u16 {
    let valor = (session_id.get() & 0x7fff) as u16;
    if valor == 0 {
        1
    } else {
        valor
    }
}

pub(crate) fn recusar(escritor: &Escritor, key_word: u8, motivo: &str) -> Result<(), Erro> {
    let mensagem = format!("result=selecao_recusada motivo={motivo}");
    log("warn", "login", &mensagem);
    resposta::responder_falha_selecao(escritor, key_word)
}

pub(crate) fn i16_coordenada(valor: i32) -> i16 {
    i16::try_from(valor).unwrap_or(if valor < 0 { i16::MIN } else { i16::MAX })
}
