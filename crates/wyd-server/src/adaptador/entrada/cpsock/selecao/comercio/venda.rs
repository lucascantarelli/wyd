//! `_MSG_Sell` (`0x037A`): venda de item do equipamento/mochila para NPC (`G-08`).

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::Sell;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::comercio_npc::{decidir_venda, DecisaoDeVenda, LadoDaVenda, ITENS_PROIBIDOS};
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
    pedido: &Sell,
) -> Result<(), Erro> {
    let Some(lado) = LadoDaVenda::de(pedido.my_type, pedido.my_pos) else {
        log(
            "warn",
            "login",
            &format!(
                "result=loja_venda_recusada sessao={} motivo=posicao_invalida my_type={} my_pos={}",
                sessao.get(),
                pedido.my_type,
                pedido.my_pos
            ),
        );
        return Ok(());
    };
    let Some(personagem) = cena.personagem_da_sessao(sessao) else {
        return Ok(());
    };
    let idx = usize::from(pedido.my_pos as u16);
    let item = match lado {
        LadoDaVenda::Equipamento => personagem.equip[idx],
        LadoDaVenda::Mochila => personagem.carry[idx],
    };
    if item.index <= 0 || ITENS_PROIBIDOS.contains(&item.index) {
        log(
            "info",
            "login",
            &format!(
                "result=loja_venda_sem_resposta sessao={} motivo=item_invalido item={}",
                sessao.get(),
                item.index
            ),
        );
        return Ok(());
    }
    let target = pedido.target_id;
    if !(MAX_USER..MAX_MOB).contains(&target) {
        log(
            "warn",
            "login",
            &format!(
                "result=loja_venda_recusada sessao={} motivo=alvo_fora_da_faixa target={target}",
                sessao.get()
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
                "result=loja_venda_painel sessao={} target={target} merchant={merchant} motivo=nao_mercador",
                sessao.get()
            ),
        );
        return responder_painel(escritor, key_word, Aviso::ApenasMercadorCompra);
    }
    let Some(npc) = npc else {
        return Ok(());
    };
    let Some(posicao) = cena.posicao_da_sessao(sessao) else {
        log(
            "warn",
            "login",
            &format!(
                "result=loja_venda_recusada sessao={} motivo=sem_posicao",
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
                "result=loja_close_shop sessao={} operacao=venda target={target} motivo=fora_da_vista",
                sessao.get()
            ),
        );
        return resposta_comercio::responder_close_shop(escritor, key_word);
    }
    let catalogo = cena.catalogo();
    let client_id = client_id(aberta.session_id);
    match decidir_venda(item, personagem.coin, &catalogo) {
        DecisaoDeVenda::RecusaSilenciosa => {
            log(
                "info",
                "login",
                &format!(
                    "result=loja_venda_sem_resposta sessao={} motivo=fora_do_catalogo item={}",
                    sessao.get(),
                    item.index
                ),
            );
            Ok(())
        }
        DecisaoDeVenda::Painel(aviso) => {
            log(
                "info",
                "login",
                &format!(
                    "result=loja_venda_painel sessao={} target={target} motivo=pocao item={}",
                    sessao.get(),
                    item.index
                ),
            );
            responder_painel(escritor, key_word, aviso)
        }
        DecisaoDeVenda::Vender {
            preco,
            moeda_depois,
        } => {
            let troca = TrocaDePersonagem {
                moeda_esperada: personagem.coin,
                moeda_resultante: moeda_depois,
                slot: lado.slot_no_banco(pedido.my_pos),
                item_esperado: Some(item),
                item_resultante: None,
            };
            registrar_tentativa(cena, sessao, personagem.character_id, OperacaoDeJogo::Venda);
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
                    OperacaoDeJogo::Venda,
                );
                return erro_de_persistencia(sessao.get(), "venda", erro);
            }
            let mut atualizado = personagem.clone();
            atualizado.coin = moeda_depois;
            match lado {
                LadoDaVenda::Equipamento => atualizado.equip[idx] = ItemResumo::VAZIO,
                LadoDaVenda::Mochila => atualizado.carry[idx] = ItemResumo::VAZIO,
            }
            cena.com_personagem_mut(sessao, |personagem| {
                personagem.coin = moeda_depois;
                match lado {
                    LadoDaVenda::Equipamento => personagem.equip[idx] = ItemResumo::VAZIO,
                    LadoDaVenda::Mochila => personagem.carry[idx] = ItemResumo::VAZIO,
                }
            });
            resposta_comercio::responder_sell_eco(escritor, key_word, pedido)?;
            let inv_type = match lado {
                LadoDaVenda::Equipamento => 0,
                LadoDaVenda::Mochila => 1,
            };
            resposta_comercio::responder_send_item(
                escritor,
                key_word,
                client_id,
                inv_type,
                pedido.my_pos as u16,
                [0u8; 8],
            )?;
            resposta_comercio::responder_update_etc(escritor, key_word, client_id, &atualizado)?;
            log(
                "info",
                "login",
                &format!(
                    "result=loja_venda sessao={} target={target} item={} preco={preco} coin_antes={} coin_depois={moeda_depois} my_type={} my_pos={}",
                    sessao.get(),
                    item.index,
                    personagem.coin,
                    pedido.my_type,
                    pedido.my_pos
                ),
            );
            Ok(())
        }
    }
}
