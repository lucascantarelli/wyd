//! Depois do `CNFAccountLogin`: espera `_MSG_CharacterLogin`, persiste a seleção e
//! responde `_MSG_CNFCharacterLogin` + `_MSG_CreateMob`.
//!
//! O loop também consome frames desconhecidos sem inventar resposta (mesmo
//! contrato tolerante do passo 0) e encerra no fechamento/timeout do socket.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{Action, CharacterLogin, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::porta::contas::FonteContas;

use super::conexao::{Conexao, Escritor};
use super::conversa as conversa_do_cpsock;
use super::leitura::Pedido;
use super::resposta;
use super::servidor::log;
use super::troca;
use super::Erro;

pub(super) fn client_id(session_id: SessionId) -> u16 {
    let valor = (session_id.get() & 0x7fff) as u16;
    if valor == 0 {
        1
    } else {
        valor
    }
}

fn recusar(escritor: &Escritor, key_word: u8, motivo: &str) -> Result<(), Erro> {
    log(
        "warn",
        "login",
        &format!("result=selecao_recusada motivo={motivo}"),
    );
    resposta::responder_falha_selecao(escritor, key_word)
}

fn i16_coordenada(valor: i32) -> i16 {
    i16::try_from(valor).unwrap_or(if valor < 0 { i16::MIN } else { i16::MAX })
}

fn tratar_action(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    pedido: &Pedido,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes)) = (aberta, sessoes) else {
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
    let velocidade = u32::try_from(action.speed).unwrap_or(0);
    let resultado =
        match sessoes.mover_personagem_com_velocidade(aberta.session_id, destino, velocidade) {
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
    resposta::responder_action(
        escritor,
        pedido.key_word,
        pedido.client_tick,
        &resposta_passo,
    )?;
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
    conexao: &mut Conexao,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    contas: &dyn FonteContas,
    personagens: &mut Vec<PersonagemResumo>,
    slot_em_cena: &mut Option<i16>,
    encerrar: &mut bool,
) -> Result<(), Erro> {
    let pedido = match conexao.ler_frame() {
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
    let escritor = conexao.escritor();
    if super::acoes::bloquear(&escritor, aberta, &pedido)? {
        return Ok(());
    }
    let opcode = pedido.opcode;
    if matches!(
        opcode,
        Some(Opcode::CreateCharacter | Opcode::DeleteCharacter)
    ) {
        return super::personagem::tratar(
            &escritor,
            sessoes,
            aberta,
            contas,
            &pedido,
            personagens,
            *slot_em_cena,
        );
    }
    if opcode == Some(Opcode::MessageChat) {
        return super::chat::tratar(&escritor, sessoes, aberta, &pedido, *slot_em_cena);
    }
    if opcode == Some(Opcode::Action) {
        return tratar_action(&escritor, sessoes, aberta, &pedido);
    }
    if opcode == Some(Opcode::MessageWhisper) {
        return troca::atender_srv(&escritor, sessoes, aberta, &pedido, *slot_em_cena, encerrar);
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
            recusar(&escritor, pedido.key_word, "corpo_invalido")?;
            log(
                "warn",
                "login",
                &format!("result=selecao_corpo_invalido erro={erro}"),
            );
            return Ok(());
        }
    };
    let Some(slot) = i16::try_from(login.slot)
        .ok()
        .filter(|slot| (0..4).contains(slot))
    else {
        recusar(&escritor, pedido.key_word, "slot_invalido")?;
        return Ok(());
    };
    let (Some(aberta), Some(sessoes)) = (aberta, sessoes) else {
        recusar(&escritor, pedido.key_word, "sessao_ausente")?;
        return Ok(());
    };
    if let Some(esperado) = aberta.slot_permitido {
        if slot != esperado {
            recusar(&escritor, pedido.key_word, "outro_personagem")?;
            return Ok(());
        }
    }
    let Some(personagem) = personagens.iter().find(|item| item.slot == slot) else {
        recusar(&escritor, pedido.key_word, "slot_vazio")?;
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
        resposta::responder_falha_selecao(&escritor, pedido.key_word)?;
        return Ok(());
    }
    let client_id = client_id(aberta.session_id);
    let cnf = resposta::cnf_personagem(personagem, slot, client_id)?;
    resposta::responder_cnf_personagem(&escritor, pedido.key_word, &cnf)?;
    let mob = resposta::create_mob(personagem, client_id)?;
    resposta::responder_create_mob(&escritor, pedido.key_word, &mob)?;
    *slot_em_cena = Some(slot);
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
    conexao: &mut Conexao,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    contas: &dyn FonteContas,
    personagens: &mut Vec<PersonagemResumo>,
) -> Result<(), Erro> {
    if let (Some(sessoes), Some(aberta)) = (sessoes, aberta) {
        sessoes.entrar_na_conversa(
            aberta.session_id,
            conversa_do_cpsock::destino_cpsock(conexao.escritor()),
        );
    }
    let mut slot_em_cena = None;
    loop {
        conexao.consumir_taxa()?;
        let mut encerrar = false;
        match selecionar(
            conexao,
            sessoes,
            aberta,
            contas,
            personagens,
            &mut slot_em_cena,
            &mut encerrar,
        ) {
            Ok(()) if encerrar => return Ok(()),
            Ok(()) => {}
            Err(Erro::Io(_)) => return Ok(()),
            Err(erro) => return Err(erro),
        }
    }
}
