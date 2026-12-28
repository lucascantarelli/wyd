//! Depois do `CNFAccountLogin`: espera `_MSG_CharacterLogin`, persiste a seleção e
//! responde `_MSG_CNFCharacterLogin` + `_MSG_CreateMob`; `CentralDeCena::registrar` envia o `PKInfo` próprio.
//!
//! O loop também consome frames desconhecidos sem inventar resposta (mesmo
//! contrato tolerante do passo 0) e encerra no fechamento/timeout do socket.
//! Cada conexão processa um frame por vez na própria thread; não há trava extra
//! por sessão.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::CharacterLogin;
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::cidade::posicao_de_entrada;
use crate::porta::contas::FonteContas;

use super::conexao::{Conexao, Escritor};
use super::conversa as conversa_do_cpsock;
use super::resposta;
use super::servidor::log;
use super::troca;
use super::visibilidade::CentralDeCena;
use super::Erro;

mod ataque;
mod ataque_apoio;
pub(super) mod bau;
pub(super) mod comercio;
mod loja;
mod movimento;
mod quest;
mod resync;
pub(super) use movimento::tratar_action;
pub(super) use resync::{recarregar_apos_conflito, registrar_tentativa};

pub(super) fn client_id(session_id: SessionId) -> u16 {
    let valor = (session_id.get() & 0x7fff) as u16;
    if valor == 0 {
        1
    } else {
        valor
    }
}

fn recusar(escritor: &Escritor, key_word: u8, motivo: &str) -> Result<(), Erro> {
    let mensagem = format!("result=selecao_recusada motivo={motivo}");
    log("warn", "login", &mensagem);
    resposta::responder_falha_selecao(escritor, key_word)
}

pub(super) fn i16_coordenada(valor: i32) -> i16 {
    i16::try_from(valor).unwrap_or(if valor < 0 { i16::MIN } else { i16::MAX })
}

fn selecionar(
    conexao: &mut Conexao,
    sessao: Option<(&SessaoAberta, &SessoesDoCanal)>,
    contas: &dyn FonteContas,
    personagens: &mut Vec<PersonagemResumo>,
    slot_em_cena: &mut Option<i16>,
    encerrar: &mut bool,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let sessoes = sessao.map(|(_, sessoes)| sessoes);
    let aberta = sessao.map(|(aberta, _)| aberta);
    let pedido = match conexao.ler_frame() {
        Ok(pedido) => pedido,
        Err(Erro::Frame(motivo)) => {
            let aviso = format!("result=tolerado camada=selecao motivo=frame detalhe={motivo}");
            log("info", "login", &aviso);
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
        return tratar_action(&escritor, sessoes, aberta, &pedido, cena);
    }
    if matches!(
        opcode,
        Some(Opcode::Attack | Opcode::AttackOne | Opcode::AttackTwo)
    ) {
        return ataque::tratar(&escritor, sessoes, aberta, *slot_em_cena, &pedido, cena);
    }
    if opcode == Some(Opcode::ReqTeleport) {
        return super::teleporte::tratar(&escritor, sessoes, aberta, *slot_em_cena, &pedido, cena);
    }
    if opcode == Some(Opcode::Restart) {
        return super::restart::tratar(&escritor, sessoes, aberta, *slot_em_cena, &pedido, cena);
    }
    if opcode == Some(Opcode::REQShopList) {
        return loja::tratar(&escritor, sessoes, aberta, *slot_em_cena, &pedido, cena);
    }
    if opcode == Some(Opcode::Quest) {
        return quest::tratar(&escritor, sessoes, aberta, *slot_em_cena, &pedido, cena);
    }
    if matches!(opcode, Some(Opcode::Buy | Opcode::Sell)) {
        return comercio::tratar(&escritor, sessoes, aberta, *slot_em_cena, &pedido, cena);
    }
    if matches!(
        opcode,
        Some(Opcode::TradingItem | Opcode::Deposit | Opcode::Withdraw)
    ) {
        return bau::tratar(&escritor, sessoes, aberta, *slot_em_cena, &pedido, cena);
    }
    if opcode == Some(Opcode::ChangeCity) {
        super::cidade::tratar(aberta, &pedido);
        return Ok(());
    }
    if opcode == Some(Opcode::MessageWhisper) {
        return troca::atender_srv(&escritor, sessoes, aberta, &pedido, *slot_em_cena, encerrar);
    }
    if opcode != Some(Opcode::CharacterLogin) {
        let tamanho = pedido.pacote.len();
        let aviso = format!("result=tolerado camada=selecao size={tamanho}");
        log("info", "login", &aviso);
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
    let (slot, repetido) = (*slot_em_cena).map_or((slot, false), |em_cena| (em_cena, true));
    let permitido = aberta.slot_permitido;
    if !repetido && permitido.is_some_and(|esperado| slot != esperado) {
        recusar(&escritor, pedido.key_word, "outro_personagem")?;
        return Ok(());
    }
    let Some(mut personagem) = personagens.iter().find(|item| item.slot == slot).cloned() else {
        recusar(&escritor, pedido.key_word, "slot_vazio")?;
        return Ok(());
    };
    if repetido {
        if let Some(cena) = cena {
            cena.ajustar_posicao(aberta.session_id, &mut personagem);
        }
    }
    if !repetido {
        let resumo = match sessoes.selecionar_personagem(aberta.session_id, personagem.character_id)
        {
            Ok(resumo) => resumo,
            Err(erro) => {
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
        };
        if let Some(fresco) = resumo {
            if let Some(entrada) = personagens
                .iter_mut()
                .find(|item| item.character_id == fresco.character_id)
            {
                *entrada = fresco.clone();
            }
            personagem = fresco;
        }
    }
    let client_id = client_id(aberta.session_id);
    let cnf = resposta::cnf_personagem(&personagem, slot, client_id)?;
    resposta::responder_cnf_personagem(&escritor, pedido.key_word, &cnf)?;
    if repetido {
        return Ok(());
    }
    let mob = resposta::create_mob(&personagem, client_id)?;
    resposta::responder_create_mob(&escritor, pedido.key_word, &mob)?;
    if let Some(cena) = cena {
        cena.registrar(aberta.session_id, escritor.clone(), personagem.clone());
    }
    *slot_em_cena = Some(slot);
    let posicao = posicao_de_entrada(&personagem);
    log(
        "info",
        "login",
        &format!(
            "result=em_cena sessao={} conta={} personagem={} slot={} client_id={client_id} pos_x={} pos_y={}",
            aberta.session_id.get(),
            aberta.account_id.get(),
            personagem.character_id.get(),
            slot,
            posicao.x,
            posicao.y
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
    cena: Option<&CentralDeCena>,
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
            aberta.zip(sessoes),
            contas,
            personagens,
            &mut slot_em_cena,
            &mut encerrar,
            cena,
        ) {
            Ok(()) if encerrar => return Ok(()),
            Ok(()) => {}
            Err(Erro::Io(_)) => return Ok(()),
            Err(
                erro @ Erro::Rede(wyd_net::error::Erro::Recusa {
                    motivo: wyd_net::error::MotivoDeRecusa::TimeoutIdle,
                    ..
                }),
            ) => {
                if let (Some(aberta), Some(cena)) = (aberta, cena) {
                    if cena.esta_morto(aberta.session_id) {
                        conexao.renovar_ociosidade();
                        #[cfg(test)]
                        cena.avisar_renovacao_ociosidade(aberta.session_id);
                        continue;
                    }
                }
                return Err(erro);
            }
            Err(erro) => return Err(erro),
        }
    }
}
