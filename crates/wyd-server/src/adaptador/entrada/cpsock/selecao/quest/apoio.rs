//! Apoio do handler de `_MSG_Quest`: vista, persistência, cena e respostas.

use std::time::{SystemTime, UNIX_EPOCH};

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::ErroSessaoPersistida;
use crate::dominio::npc::NpcPronto;
use crate::dominio::quest::{LugarDoItem, MudancaDeItem};
use crate::dominio::visibilidade::na_vista;
use crate::porta::quest::AlteracaoDeItem;

use super::super::super::conexao::Escritor;
use super::super::super::item_wire::item_bytes;
use super::super::super::resposta_comercio;
use super::super::super::servidor::log;
use super::super::super::visibilidade::CentralDeCena;
use super::super::super::Erro;

pub(super) fn recusar(sessao: u64, motivo: &str) {
    log(
        "warn",
        "login",
        &format!("result=quest_recusada sessao={sessao} motivo={motivo}"),
    );
}

pub(super) fn erro_persistencia(sessao: u64, erro: ErroSessaoPersistida) -> Result<(), Erro> {
    log(
        "warn",
        "login",
        &format!("result=quest_recusada sessao={sessao} motivo=persistencia erro={erro}"),
    );
    if matches!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
    ) {
        return Err(Erro::Persistencia(format!("quest incerta: {erro}")));
    }
    Ok(())
}

pub(super) fn na_vista_do_npc(cena: &CentralDeCena, sessao: SessionId, npc: &NpcPronto) -> bool {
    let Some(posicao) = cena.posicao_da_sessao(sessao) else {
        recusar(sessao.get(), "sem_posicao");
        return false;
    };
    if na_vista(posicao, npc.posicao) {
        true
    } else {
        recusar(sessao.get(), "fora_da_vista");
        false
    }
}

pub(super) fn semente(sessao: u64) -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duracao| {
            u64::try_from(duracao.as_nanos()).unwrap_or(u64::MAX)
        });
    nanos ^ (sessao.rotate_left(32)) ^ 0x9E37_79B9_7F4A_7C15
}

pub(super) fn mudancas_para_persistencia(mudancas: &[MudancaDeItem]) -> Vec<AlteracaoDeItem> {
    mudancas
        .iter()
        .map(|mudanca| AlteracaoDeItem {
            slot: mudanca.slot_no_banco(),
            item_esperado: mudanca.esperado,
            item_resultante: mudanca.resultado,
        })
        .collect()
}

pub(super) fn aplicar_na_cena(cena: &CentralDeCena, sessao: SessionId, mudancas: &[MudancaDeItem]) {
    cena.com_personagem_mut(sessao, |em_cena| {
        for mudanca in mudancas {
            let valor = mudanca.resultado.unwrap_or(ItemResumo::VAZIO);
            let slot = usize::from(mudanca.slot);
            match mudanca.lugar {
                LugarDoItem::Mochila => {
                    if let Some(alvo) = em_cena.carry.get_mut(slot) {
                        *alvo = valor;
                    }
                }
                LugarDoItem::Equipamento => {
                    if let Some(alvo) = em_cena.equip.get_mut(slot) {
                        *alvo = valor;
                    }
                }
            }
        }
    });
}

pub(super) fn responder_mudancas(
    escritor: &Escritor,
    key_word: u8,
    cliente: u16,
    classe: i16,
    mudancas: &[MudancaDeItem],
) -> Result<(), Erro> {
    for mudanca in mudancas {
        let item = mudanca.resultado.unwrap_or(ItemResumo::VAZIO);
        match mudanca.lugar {
            LugarDoItem::Mochila => resposta_comercio::responder_send_item_carry(
                escritor,
                key_word,
                cliente,
                i16::from(mudanca.slot),
                item,
                classe,
            )?,
            LugarDoItem::Equipamento => {
                let slot = usize::from(mudanca.slot);
                resposta_comercio::responder_send_item(
                    escritor,
                    key_word,
                    cliente,
                    0,
                    u16::from(mudanca.slot),
                    item_bytes(item, slot, classe),
                )?;
            }
        }
    }
    Ok(())
}
