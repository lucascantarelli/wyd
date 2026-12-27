//! Handler de `_MSG_REQShopList` (`0x027B`) no CPSock (`G-08`).
//!
//! Valida personagem em cena, alvo em `MAX_USER..MAX_MOB` e a regra de `merchant` do domínio
//! (`merchant=0` → `MessagePanel`; `1/19` → fala mínima do NPC e `ShopList` com os itens de
//! `content.npc_shop_item` se o NPC está na vista; `merchant=2` → baú da conta via
//! `UpdateCargoCoin` + `SendItem` (`H` até a captura 7662); demais códigos sem resposta).

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::{ReqShopList, ShopList, WirePayload};

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::npc::{self, AcaoDeLoja, NpcPronto, MAX_MOB, MAX_USER, TAXA_DE_LOJA};
use crate::dominio::visibilidade::na_vista;

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::resposta;
use super::super::resposta_bau;
use super::super::resposta_loja;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;
use super::client_id;

fn slot_ocupado(item: &[u8; 8]) -> bool {
    i16::from_le_bytes([item[0], item[1]]) != 0
}

fn recusar(sessao: u64, motivo: &str) {
    log(
        "warn",
        "login",
        &format!("result=loja_recusada sessao={sessao} motivo={motivo}"),
    );
}

fn na_vista_do_npc(cena: &CentralDeCena, sessao: SessionId, npc: &NpcPronto) -> bool {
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

pub(crate) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(cena)) = (aberta, cena) else {
        log(
            "warn",
            "login",
            "result=loja_recusada motivo=sessao_ausente",
        );
        return Ok(());
    };
    let sessao = aberta.session_id;
    if slot_em_cena.is_none() {
        recusar(sessao.get(), "sem_personagem");
        return Ok(());
    }
    let pedido_loja = match ReqShopList::decode_checked(&pedido.pacote) {
        Ok(pedido_loja) => pedido_loja,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=loja_recusada sessao={} motivo=corpo_invalido erro={erro}",
                    sessao.get()
                ),
            );
            return Ok(());
        }
    };
    let target = pedido_loja.target;
    if !(MAX_USER..MAX_MOB).contains(&target) {
        log(
            "warn",
            "login",
            &format!(
                "result=loja_recusada sessao={} motivo=alvo_fora_da_faixa target={target}",
                sessao.get()
            ),
        );
        return Ok(());
    }
    let npc = cena.npc_por_mob_id(target);
    let merchant = npc.as_ref().map_or(0, |npc| npc.merchant);
    let itens = npc.as_ref().map_or(&[][..], |npc| npc.loja.as_slice());
    let acao = match npc::atender(merchant, itens) {
        Ok(acao) => acao,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=loja_recusada sessao={} target={target} motivo=dialogo_invalido erro={erro}",
                    sessao.get()
                ),
            );
            return Ok(());
        }
    };
    match acao {
        AcaoDeLoja::Painel(texto) => {
            resposta::responder_mensagem_painel(escritor, pedido.key_word, texto)?;
            log(
                "info",
                "login",
                &format!(
                    "result=loja_painel sessao={} target={target} merchant={merchant}",
                    sessao.get()
                ),
            );
        }
        AcaoDeLoja::AbrirBau => {
            let Some(npc) = npc else {
                return Ok(());
            };
            if !na_vista_do_npc(cena, sessao, &npc) {
                return Ok(());
            }
            let Some(sessoes) = sessoes else {
                recusar(sessao.get(), "sessao_ausente");
                return Ok(());
            };
            let bau = match sessoes.carregar_bau(aberta.account_id) {
                Ok(bau) => bau,
                Err(erro) => {
                    log(
                        "warn",
                        "login",
                        &format!(
                            "result=bau_recusado sessao={} target={target} motivo=persistencia erro={erro}",
                            sessao.get()
                        ),
                    );
                    return Ok(());
                }
            };
            let moeda = bau.coin;
            let mut itens = bau.itens;
            itens.sort_by_key(|item| item.slot);
            let cliente = client_id(aberta.session_id);
            resposta_bau::responder_update_cargo_coin(escritor, pedido.key_word, cliente, moeda)?;
            for item_bau in &itens {
                resposta_bau::responder_send_item_bau(
                    escritor,
                    pedido.key_word,
                    cliente,
                    item_bau.slot,
                    item_bau.item,
                )?;
            }
            log(
                "info",
                "login",
                &format!(
                    "result=bau_aberto sessao={} target={target} moeda={moeda} itens={}",
                    sessao.get(),
                    itens.len()
                ),
            );
        }
        AcaoDeLoja::Silenciosa => {
            log(
                "info",
                "login",
                &format!(
                    "result=loja_sem_resposta sessao={} target={target} merchant={merchant}",
                    sessao.get()
                ),
            );
        }
        AcaoDeLoja::AbrirLista {
            shop_type,
            itens,
            saudacao,
        } => {
            let Some(npc) = npc else {
                return Ok(());
            };
            if !na_vista_do_npc(cena, sessao, &npc) {
                return Ok(());
            }
            resposta_loja::responder_fala_npc(escritor, pedido.key_word, npc.mob_id, saudacao)?;
            let lista = ShopList {
                shop_type,
                items: *itens,
                tax: TAXA_DE_LOJA,
            };
            resposta_loja::responder_shop_list(escritor, pedido.key_word, &lista)?;
            let ocupados = lista.items.iter().filter(|item| slot_ocupado(item)).count();
            log(
                "info",
                "login",
                &format!(
                    "result=loja_aberta sessao={} target={target} merchant={merchant} shop_type={shop_type} itens={ocupados}",
                    sessao.get()
                ),
            );
        }
    }
    Ok(())
}
