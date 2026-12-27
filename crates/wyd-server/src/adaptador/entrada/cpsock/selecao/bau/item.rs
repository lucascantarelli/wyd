//! `_MSG_TradingItem` (`0x0376`): troca de slots entre equipamento, mochila e baú.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::TradingItem;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::bau::{
    acesso_remoto_ao_cargo, decidir_movimento, eh_guarda_do_cargo, usa_cargo, validar_movimento,
    DecisaoDeMovimento, LocalDeMovimento, LugarDoItem,
};
use crate::dominio::npc::{MAX_MOB, MAX_USER};
use crate::dominio::visibilidade::na_vista;
use crate::infra::metricas_operacoes::OperacaoDeJogo;
use crate::porta::bau::{LocalDeItem, MovimentoDoBau};

use super::super::super::conexao::Escritor;
use super::super::super::item_wire::{item_bytes, item_bytes_de_bau};
use super::super::super::resposta;
use super::super::super::resposta_bau;
use super::super::super::resposta_comercio;
use super::super::super::servidor::log;
use super::super::super::visibilidade::CentralDeCena;
use super::super::super::Erro;
use super::super::{client_id, recarregar_apos_conflito, registrar_tentativa};
use super::erro_de_persistencia;

fn perto_do_guarda(cena: &CentralDeCena, sessao: SessionId, warp_id: i32) -> bool {
    let Ok(id) = u16::try_from(warp_id) else {
        return false;
    };
    if !(MAX_USER..MAX_MOB).contains(&id) {
        return false;
    }
    let Some(npc) = cena.npc_por_mob_id(id) else {
        return false;
    };
    if !eh_guarda_do_cargo(npc.merchant) {
        return false;
    }
    cena.posicao_da_sessao(sessao)
        .is_some_and(|posicao| na_vista(posicao, npc.posicao))
}

fn local_do_porta(local: LocalDeMovimento) -> LocalDeItem {
    match local.lugar {
        LugarDoItem::Equipamento => LocalDeItem::Equipamento { slot: local.slot },
        LugarDoItem::Mochila => LocalDeItem::Mochila { slot: local.slot },
        LugarDoItem::Bau => LocalDeItem::Bau { slot: local.slot },
    }
}

fn bytes_do_slot(local: LocalDeMovimento, item: Option<ItemResumo>, classe: i16) -> [u8; 8] {
    let Some(item) = item else {
        return [0u8; 8];
    };
    match local.lugar {
        LugarDoItem::Equipamento => item_bytes(item, usize::from(local.slot), classe),
        LugarDoItem::Mochila => item_bytes(item, 16 + usize::from(local.slot), classe),
        LugarDoItem::Bau => item_bytes_de_bau(item),
    }
}

fn aplicar_na_cena(
    cena: &CentralDeCena,
    sessao: SessionId,
    origem: LocalDeMovimento,
    destino: LocalDeMovimento,
    origem_resultante: Option<ItemResumo>,
    destino_resultante: Option<ItemResumo>,
) {
    let valor = |item: Option<ItemResumo>| item.unwrap_or(ItemResumo::VAZIO);
    cena.com_personagem_mut(sessao, |personagem| {
        for (local, item) in [
            (origem, valor(origem_resultante)),
            (destino, valor(destino_resultante)),
        ] {
            match local.lugar {
                LugarDoItem::Equipamento => {
                    personagem.equip[usize::from(local.slot)] = item;
                }
                LugarDoItem::Mochila => {
                    personagem.carry[usize::from(local.slot)] = item;
                }
                LugarDoItem::Bau => {}
            }
        }
    });
}

pub(super) fn tratar(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    aberta: &SessaoAberta,
    cena: &CentralDeCena,
    sessoes: &SessoesDoCanal,
    pedido: &TradingItem,
) -> Result<(), Erro> {
    let Some(personagem) = cena.personagem_da_sessao(sessao) else {
        return Ok(());
    };
    if usa_cargo(pedido.dest_place, pedido.src_place)
        && !acesso_remoto_ao_cargo(personagem.class, personagem.learned_skill_mask)
        && !perto_do_guarda(cena, sessao, pedido.warp_id)
    {
        log(
            "info",
            "login",
            &format!(
                "result=bau_item_close_cargo sessao={} warp_id={} motivo=fora_do_guarda",
                sessao.get(),
                pedido.warp_id
            ),
        );
        return resposta_bau::responder_close_cargo(escritor, key_word);
    }
    let Some((origem, destino)) = validar_movimento(
        pedido.dest_place,
        pedido.dest_slot,
        pedido.src_place,
        pedido.src_slot,
    ) else {
        log(
            "info",
            "login",
            &format!(
                "result=bau_item_sem_resposta sessao={} src={}/{} dest={}/{}",
                sessao.get(),
                pedido.src_place,
                pedido.src_slot,
                pedido.dest_place,
                pedido.dest_slot
            ),
        );
        return Ok(());
    };
    let mut itens_do_bau = Vec::with_capacity(2);
    for local in [origem, destino] {
        if local.lugar != LugarDoItem::Bau {
            continue;
        }
        match sessoes.carregar_item_do_bau(aberta.account_id, local.slot) {
            Ok(Some(item_bau)) => itens_do_bau.push(item_bau),
            Ok(None) => {}
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=bau_item_recusado sessao={} motivo=persistencia erro={erro}",
                        sessao.get()
                    ),
                );
                return Ok(());
            }
        }
    }
    let decisao = decidir_movimento(
        pedido.dest_place,
        pedido.dest_slot,
        pedido.src_place,
        pedido.src_slot,
        &personagem,
        &itens_do_bau,
    );
    match decisao {
        DecisaoDeMovimento::Silenciosa => {
            log(
                "info",
                "login",
                &format!(
                    "result=bau_item_sem_resposta sessao={} src={}/{} dest={}/{}",
                    sessao.get(),
                    pedido.src_place,
                    pedido.src_slot,
                    pedido.dest_place,
                    pedido.dest_slot
                ),
            );
            Ok(())
        }
        DecisaoDeMovimento::Mover {
            origem,
            destino,
            origem_esperada,
            origem_resultante,
            destino_esperado,
            destino_resultante,
        } => {
            let movimento = MovimentoDoBau {
                origem: local_do_porta(origem),
                destino: local_do_porta(destino),
                origem_esperada,
                origem_resultante,
                destino_esperado,
                destino_resultante,
            };
            registrar_tentativa(
                cena,
                sessao,
                personagem.character_id,
                OperacaoDeJogo::BauItem,
            );
            if let Err(erro) = sessoes.persistir_item_do_bau(
                sessao,
                aberta.account_id,
                personagem.character_id,
                movimento,
            ) {
                recarregar_apos_conflito(
                    cena,
                    sessao,
                    aberta.account_id,
                    sessoes,
                    personagem.character_id,
                    &erro,
                    OperacaoDeJogo::BauItem,
                );
                return erro_de_persistencia(sessao.get(), "item", erro);
            }
            aplicar_na_cena(
                cena,
                sessao,
                origem,
                destino,
                origem_resultante,
                destino_resultante,
            );
            let cliente = client_id(aberta.session_id);
            resposta::responder_payload_com_tick(escritor, key_word, cliente, 0, pedido)?;
            for (local, item) in [(origem, origem_resultante), (destino, destino_resultante)] {
                resposta_comercio::responder_send_item(
                    escritor,
                    key_word,
                    cliente,
                    local.inv_type(),
                    u16::from(local.slot),
                    bytes_do_slot(local, item, personagem.class),
                )?;
            }
            let origem_idx = origem_esperada.as_ref().map_or(0, |item| item.index);
            let destino_idx = destino_esperado.as_ref().map_or(0, |item| item.index);
            log(
                "info",
                "login",
                &format!(
                    "result=bau_item_movido sessao={} origem={:?}/{} item={origem_idx} destino={:?}/{} item={destino_idx}",
                    sessao.get(),
                    origem.lugar,
                    origem.slot,
                    destino.lugar,
                    destino.slot
                ),
            );
            Ok(())
        }
    }
}
