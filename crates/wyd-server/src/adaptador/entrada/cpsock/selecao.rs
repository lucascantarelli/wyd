//! Depois do `CNFAccountLogin`: espera `_MSG_CharacterLogin`, persiste a seleção e
//! responde `_MSG_CNFCharacterLogin` + `_MSG_CreateMob`.
//!
//! O loop também consome frames desconhecidos sem inventar resposta (mesmo
//! contrato tolerante do passo 0) e encerra no fechamento/timeout do socket.

use std::net::TcpStream;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{Action, CharacterLogin, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};

use super::leitura::{ler_frame, Pedido};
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

fn i16_coordenada(valor: i32) -> i16 {
    i16::try_from(valor).unwrap_or(if valor < 0 { i16::MIN } else { i16::MAX })
}

fn tratar_action(
    stream: &mut TcpStream,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<SessaoAberta>,
    pedido: &Pedido,
) -> Result<(), Erro> {
    let Some(aberta) = aberta else {
        log(
            "warn",
            "login",
            "result=movimento_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    let Some(sessoes) = sessoes else {
        log(
            "warn",
            "login",
            "result=movimento_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    let action = match Action::decode_checked(&pedido.pacote) {
        Ok(action) => action,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!("result=movimento_recusado motivo=corpo_invalido erro={erro}"),
            );
            return Ok(());
        }
    };
    let destino = Ponto::novo(i32::from(action.target_x), i32::from(action.target_y));
    let resultado = match sessoes.mover_personagem(aberta.session_id, destino) {
        Ok(posicao) => posicao,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=movimento_recusado sessao={} erro={erro}",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
    };
    let x = i16_coordenada(resultado.x);
    let y = i16_coordenada(resultado.y);
    let resposta_passo = Action {
        pos_x: x,
        pos_y: y,
        target_x: x,
        target_y: y,
        ..action
    };
    resposta::responder_action(stream, pedido.key_word, pedido.client_tick, &resposta_passo)?;
    log(
        "info",
        "login",
        &format!(
            "result=passo sessao={} pos_x={x} pos_y={y} client_tick={}",
            aberta.session_id.get(),
            pedido.client_tick
        ),
    );
    Ok(())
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
    if opcode == Some(Opcode::Action) {
        return tratar_action(stream, sessoes, aberta, &pedido);
    }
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
