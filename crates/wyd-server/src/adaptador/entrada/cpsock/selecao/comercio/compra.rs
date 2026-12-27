//! `_MSG_Buy` (`0x0379`): compra de um slot da lista de loja do NPC (`G-08`).

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::Buy;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::comercio_npc::{decidir_compra, posicao_de_compra_valida, DecisaoDeCompra};
use crate::dominio::npc::{Aviso, MAX_MOB, MAX_USER};
use crate::dominio::visibilidade::na_vista;
use crate::infra::metricas_operacoes::OperacaoDeJogo;
use crate::porta::repositorio_sessao::TrocaDePersonagem;

use super::super::super::conexao::Escritor;
use super::super::super::resposta_comercio;
use super::super::super::servidor::log;
use super::super::super::visibilidade::CentralDeCena;
use super::super::super::Erro;
use super::super::{client_id, recarregar_apos_conflito, registrar_tentativa};
use super::{erro_de_persistencia, responder_painel};

pub(super) fn tratar(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    aberta: &SessaoAberta,
    cena: &CentralDeCena,
    sessoes: &SessoesDoCanal,
    pedido: &Buy,
) -> Result<(), Erro> {
    let target = pedido.target_id;
    if !(MAX_USER..MAX_MOB).contains(&target)
        || !posicao_de_compra_valida(pedido.target_inven_pos, pedido.my_inven_pos)
    {
        log(
            "warn",
            "login",
            &format!(
                "result=loja_compra_recusada sessao={} motivo=posicao_invalida target={} target_inven_pos={} my_inven_pos={}",
                sessao.get(),
                target,
                pedido.target_inven_pos,
                pedido.my_inven_pos
            ),
        );
        return Ok(());
    }
    let npc = cena.npc_por_mob_id(target);
    let merchant = npc.as_ref().map_or(0, |npc| npc.merchant);
    if merchant != 1 {
        log(
            "info",
            "login",
            &format!(
                "result=loja_compra_painel sessao={} target={target} merchant={merchant} motivo=nao_mercador",
                sessao.get()
            ),
        );
        return responder_painel(escritor, key_word, Aviso::ApenasMercadorVende);
    }
    let Some(npc) = npc else {
        return Ok(());
    };
    let Some(posicao) = cena.posicao_da_sessao(sessao) else {
        log(
            "warn",
            "login",
            &format!(
                "result=loja_compra_recusada sessao={} motivo=sem_posicao",
                sessao.get()
            ),
        );
        return Ok(());
    };
    if !na_vista(posicao, npc.posicao) {
        log(
            "info",
            "login",
            &format!(
                "result=loja_close_shop sessao={} operacao=compra target={target} motivo=fora_da_vista",
                sessao.get()
            ),
        );
        return resposta_comercio::responder_close_shop(escritor, key_word);
    }
    let Some(item_loja) = npc
        .loja
        .iter()
        .find(|item| i16::from(item.slot) == pedido.target_inven_pos)
    else {
        log(
            "info",
            "login",
            &format!(
                "result=loja_compra_sem_resposta sessao={} target={target} motivo=slot_vazio slot={}",
                sessao.get(),
                pedido.target_inven_pos
            ),
        );
        return Ok(());
    };
    let Some(personagem) = cena.personagem_da_sessao(sessao) else {
        return Ok(());
    };
    let idx = usize::from(pedido.my_inven_pos as u16);
    let atual = personagem.carry[idx];
    let destino = (atual.index > 0).then_some(atual);
    let catalogo = cena.catalogo();
    let client_id = client_id(aberta.session_id);
    match decidir_compra(destino, item_loja, personagem.coin, &catalogo) {
        DecisaoDeCompra::RecusaSilenciosa => {
            log(
                "info",
                "login",
                &format!(
                    "result=loja_compra_sem_resposta sessao={} target={target} motivo=fora_do_catalogo item={}",
                    sessao.get(),
                    item_loja.item_index
                ),
            );
            Ok(())
        }
        DecisaoDeCompra::Painel(aviso) => {
            log(
                "info",
                "login",
                &format!(
                    "result=loja_compra_painel sessao={} target={target} motivo=sem_dinheiro item={}",
                    sessao.get(),
                    item_loja.item_index
                ),
            );
            responder_painel(escritor, key_word, aviso)
        }
        DecisaoDeCompra::ReenviarSlot(atual) => {
            resposta_comercio::responder_send_item_carry(
                escritor,
                key_word,
                client_id,
                pedido.my_inven_pos,
                atual,
                personagem.class,
            )?;
            log(
                "info",
                "login",
                &format!(
                    "result=loja_compra_resync sessao={} target={target} slot={} item={}",
                    sessao.get(),
                    pedido.my_inven_pos,
                    atual.index
                ),
            );
            Ok(())
        }
        DecisaoDeCompra::Comprar {
            item,
            preco,
            moeda_depois,
        } => {
            let slot = 16 + idx as u8;
            let troca = TrocaDePersonagem {
                moeda_esperada: personagem.coin,
                moeda_resultante: moeda_depois,
                slot,
                item_esperado: None,
                item_resultante: Some(item),
            };
            registrar_tentativa(
                cena,
                sessao,
                personagem.character_id,
                OperacaoDeJogo::Compra,
            );
            if let Err(erro) = sessoes.persistir_comercio(
                sessao,
                aberta.account_id,
                personagem.character_id,
                troca,
            ) {
                recarregar_apos_conflito(
                    cena,
                    sessao,
                    aberta.account_id,
                    sessoes,
                    personagem.character_id,
                    &erro,
                    OperacaoDeJogo::Compra,
                );
                return erro_de_persistencia(sessao.get(), "compra", erro);
            }
            let mut atualizado = personagem.clone();
            atualizado.coin = moeda_depois;
            atualizado.carry[idx] = item;
            cena.com_personagem_mut(sessao, |personagem| {
                personagem.coin = moeda_depois;
                personagem.carry[idx] = item;
            });
            resposta_comercio::responder_buy_eco(escritor, key_word, pedido, moeda_depois)?;
            resposta_comercio::responder_update_etc(escritor, key_word, client_id, &atualizado)?;
            resposta_comercio::responder_send_item_carry(
                escritor,
                key_word,
                client_id,
                pedido.my_inven_pos,
                item,
                atualizado.class,
            )?;
            log(
                "info",
                "login",
                &format!(
                    "result=loja_compra sessao={} target={target} item={} preco={preco} coin_antes={} coin_depois={moeda_depois} slot={}",
                    sessao.get(),
                    item_loja.item_index,
                    personagem.coin,
                    pedido.my_inven_pos
                ),
            );
            Ok(())
        }
    }
}
