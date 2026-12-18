//! Handler de `_MSG_MessageChat` (`0x0333`) no CPSock.
//!
//! O domínio decide canal, alcance, sussurro/grito, `/gm`, mute e filtro; a
//! aplicação delega à conversa do canal. O texto nunca entra em log
//! (`LPRT-10`); só sessão, canal, tamanho em bytes e quantidade de destinos.

use wyd_protocol::payload::{MessageChat, WirePayload};

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::conversa::ResultadoDeChat;

use super::conexao::Escritor;
use super::leitura::Pedido;
use super::resposta;
use super::servidor::log;
use super::Erro;

pub(super) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    pedido: &Pedido,
    slot_em_cena: Option<i16>,
) -> Result<(), Erro> {
    let (Some(sessoes), Some(aberta)) = (sessoes, aberta) else {
        log(
            "warn",
            "login",
            "result=chat_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    if slot_em_cena.is_none() {
        log(
            "warn",
            "login",
            &format!(
                "result=chat_recusado sessao={} motivo=sem_personagem",
                aberta.session_id.get()
            ),
        );
        return resposta::responder_mensagem_painel(
            escritor,
            pedido.key_word,
            "Selecione um personagem antes de conversar",
        );
    }
    let chat = match MessageChat::decode_checked(&pedido.pacote) {
        Ok(chat) => chat,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=chat_recusado sessao={} motivo=corpo_invalido erro={erro}",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
    };
    let resultado = match sessoes.processar_chat(aberta.session_id, chat.text_bytes()) {
        Ok(resultado) => resultado,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=chat_recusado sessao={} motivo={erro}",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
    };
    match resultado {
        ResultadoDeChat::Entregue {
            canal,
            destinatarios,
            bytes,
        } => log(
            "info",
            "login",
            &format!(
                "result=chat sessao={} canal={} bytes={} destinatarios={destinatarios}",
                aberta.session_id.get(),
                canal.como_str(),
                bytes
            ),
        ),
        ResultadoDeChat::Ignorado(motivo) => log(
            "info",
            "login",
            &format!(
                "result=chat_ignorado sessao={} motivo={}",
                aberta.session_id.get(),
                motivo.como_str()
            ),
        ),
        ResultadoDeChat::Recusado(recusa) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=chat_recusado sessao={} motivo={}",
                    aberta.session_id.get(),
                    recusa.como_str()
                ),
            );
            resposta::responder_mensagem_painel(escritor, pedido.key_word, recusa.mensagem())?;
        }
        ResultadoDeChat::Aviso(texto) => {
            log(
                "info",
                "login",
                &format!("result=chat_comando sessao={}", aberta.session_id.get()),
            );
            resposta::responder_mensagem_painel(escritor, pedido.key_word, texto)?;
        }
    }
    Ok(())
}
