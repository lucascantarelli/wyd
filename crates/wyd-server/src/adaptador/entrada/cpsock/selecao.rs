//! Depois do `CNFAccountLogin`: espera `_MSG_CharacterLogin`, persiste a seleção e
//! responde `_MSG_CNFCharacterLogin` + `_MSG_CreateMob`.
//!
//! O loop também consome frames desconhecidos sem inventar resposta (mesmo
//! contrato tolerante do passo 0) e encerra no fechamento/timeout do socket.

use std::net::TcpStream;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::CharacterLogin;
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};

use super::leitura::ler_frame;
use super::resposta;
use super::servidor::log;
use super::{Erro, OCIOSIDADE_SESSAO};

fn client_id(session_id: SessionId) -> u16 {
    let valor = (session_id.get() & 0x7fff) as u16;
    if valor == 0 {
        1
    } else {
        valor
    }
}

fn recusar(stream: &mut TcpStream, key_word: u8, motivo: &str) -> Result<(), Erro> {
    log(
        "warn",
        "login",
        &format!("result=selecao_recusada motivo={motivo}"),
    );
    resposta::responder_falha_selecao(stream, key_word)
}

fn selecionar(
    stream: &mut TcpStream,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<SessaoAberta>,
    personagens: &[PersonagemResumo],
) -> Result<(), Erro> {
    let pedido = match ler_frame(stream) {
        Ok(pedido) => pedido,
        Err(Erro::Frame(motivo)) => {
            log(
                "info",
                "login",
                &format!("result=tolerado camada=selecao motivo=frame detalhe={motivo}"),
            );
            return Ok(());
        }
        Err(erro) => return Err(erro),
    };
    let opcode = pedido.opcode;
    if opcode != Some(Opcode::CharacterLogin) {
        let tamanho = pedido.pacote.len();
        log(
            "info",
            "login",
            &format!("result=tolerado camada=selecao size={tamanho}"),
        );
        return Ok(());
    }
    let login = match CharacterLogin::decode_client(&pedido.pacote) {
        Ok(login) => login,
        Err(erro) => {
            recusar(stream, pedido.key_word, "corpo_invalido")?;
            log(
                "warn",
                "login",
                &format!("result=selecao_corpo_invalido erro={erro}"),
            );
            return Ok(());
        }
    };
    let Some(slot) = i16::try_from(login.slot).ok() else {
        recusar(stream, pedido.key_word, "slot_invalido")?;
        return Ok(());
    };
    let Some(personagem) = personagens.iter().find(|item| item.slot == slot) else {
        recusar(stream, pedido.key_word, "slot_vazio")?;
        return Ok(());
    };
    let Some(aberta) = aberta else {
        recusar(stream, pedido.key_word, "sessao_ausente")?;
        return Ok(());
    };
    let Some(sessoes) = sessoes else {
        recusar(stream, pedido.key_word, "sessao_ausente")?;
        return Ok(());
    };
    if let Err(erro) = sessoes.selecionar_personagem(aberta.session_id, personagem.character_id) {
        log(
            "warn",
            "login",
            &format!(
                "result=selecao_recusada motivo=persistencia sessao={} personagem={} erro={erro}",
                aberta.session_id.get(),
                personagem.character_id.get()
            ),
        );
        resposta::responder_falha_selecao(stream, pedido.key_word)?;
        return Ok(());
    }
    let client_id = client_id(aberta.session_id);
    let cnf = resposta::cnf_personagem(personagem, slot, client_id)?;
    resposta::responder_cnf_personagem(stream, pedido.key_word, &cnf)?;
    let mob = resposta::create_mob(personagem, client_id)?;
    resposta::responder_create_mob(stream, pedido.key_word, &mob)?;
    log(
        "info",
        "login",
        &format!(
            "result=em_cena sessao={} conta={} personagem={} slot={} client_id={client_id}",
            aberta.session_id.get(),
            aberta.account_id.get(),
            personagem.character_id.get(),
            slot
        ),
    );
    Ok(())
}

/// Consome frames da conexão até o cliente sair; cada `CharacterLogin` válido
/// persiste a seleção e responde com a entrada em cena.
///
/// # Errors
///
/// Devolve [`Erro::Io`] tratado como desconexão normal (retorna `Ok(())`) e
/// propaga erro de persistência, de frame ou de resposta.
pub(super) fn manter(
    stream: &mut TcpStream,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<SessaoAberta>,
    personagens: &[PersonagemResumo],
) -> Result<(), Erro> {
    let _ = stream.set_read_timeout(Some(OCIOSIDADE_SESSAO));
    loop {
        match selecionar(stream, sessoes, aberta, personagens) {
            Ok(()) => {}
            Err(Erro::Io(_)) => return Ok(()),
            Err(erro) => return Err(erro),
        }
    }
}
