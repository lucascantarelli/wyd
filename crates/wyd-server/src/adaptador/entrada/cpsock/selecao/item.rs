//! Handler CPSock de `_MSG_UseItem` (`0x0373`): poções de HP/MP da mochila.
//!
//! Fonte: `_MSG_UseItem.cpp:101-148` e `handler/item.go:1123-1164` (`useHealPotion`).
//! `EF_VOLATILE=1`; soma `EF_HP`/`EF_MP` em `ReqHp`/`ReqMp`, consome uma unidade,
//! reenvia `SendItem` e `SetHpMp`. Uso dentro de `PotionDelay=100ms` reenvia o slot
//! sem consumir. A pilha é persistida por `SaveCharacterReward` antes de aplicar.

use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{SetHpMp, UseItem, WirePayload};

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::resposta;
use super::super::resposta_comercio::responder_send_item_carry;
use super::super::servidor::log;
use super::super::visibilidade::{CentralDeCena, DecisaoDeUso, RecusaDeUso};
use super::super::Erro;
use super::client_id;

/// Trata um frame `_MSG_UseItem` já passado pelo gate do canal e pelo login.
pub(super) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes), Some(cena)) = (aberta, sessoes, cena) else {
        log(
            "warn",
            "login",
            "result=useitem_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    if slot_em_cena.is_none() {
        log(
            "warn",
            "login",
            &format!(
                "result=useitem_recusado sessao={} motivo=sem_personagem",
                aberta.session_id.get()
            ),
        );
        return Ok(());
    }
    let uso = match UseItem::decode_checked(&pedido.pacote) {
        Ok(uso) => uso,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=useitem_recusado sessao={} motivo=corpo_invalido erro={erro}",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
    };
    let sessao_id = client_id(aberta.session_id);
    let agora = cena.agora_milissegundos();
    let decisao = match cena.decidir_uso_de_pocao(
        aberta.session_id,
        uso.sour_type,
        uso.sour_pos,
        agora,
    ) {
        Ok(decisao) => decisao,
        Err(RecusaDeUso::ForaDaCena) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=useitem_recusado sessao={} motivo=sem_cena",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
        Err(RecusaDeUso::ItemInvalido) => {
            log(
                "info",
                "login",
                &format!(
                    "result=useitem_recusado sessao={} motivo=item_invalido sour_type={} sour_pos={}",
                    aberta.session_id.get(),
                    uso.sour_type,
                    uso.sour_pos
                ),
            );
            return Ok(());
        }
    };
    let DecisaoDeUso::Usar(plano) = decisao else {
        let DecisaoDeUso::RecusadaPorDelay(item) = decisao else {
            return Ok(());
        };
        let classe = cena
            .personagem_da_sessao(aberta.session_id)
            .map_or(0, |personagem| personagem.class);
        let slot = i16::try_from(uso.sour_pos).unwrap_or(0);
        responder_send_item_carry(escritor, pedido.key_word, sessao_id, slot, item, classe)?;
        log(
            "info",
            "login",
            &format!(
                "result=useitem_recusado sessao={} motivo=delay item={} slot={}",
                aberta.session_id.get(),
                item.index,
                uso.sour_pos
            ),
        );
        return Ok(());
    };
    if let Err(erro) =
        sessoes.persistir_recompensa(plano.sessao, plano.conta, plano.personagem, &plano.save)
    {
        log(
            "warn",
            "login",
            &format!(
                "result=useitem_persistencia_recusada sessao={} personagem={} item={} slot={} erro={erro}",
                plano.sessao.get(),
                plano.personagem.get(),
                plano.item_antes.index,
                plano.slot
            ),
        );
        if matches!(
            erro,
            ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
        ) {
            return Err(Erro::Persistencia(format!("useitem incerto: {erro}")));
        }
        return Ok(());
    }
    let Some(relato) = cena.aplicar_uso_de_pocao(&plano, agora) else {
        log(
            "warn",
            "login",
            &format!(
                "result=useitem_nao_aplicado sessao={} personagem={} item={} slot={}",
                plano.sessao.get(),
                plano.personagem.get(),
                plano.item_antes.index,
                plano.slot
            ),
        );
        return Ok(());
    };
    responder_send_item_carry(
        escritor,
        pedido.key_word,
        sessao_id,
        i16::from(plano.slot),
        relato.item_depois,
        plano.classe,
    )?;
    let hpmp = SetHpMp {
        hp: relato.hp,
        mp: relato.mp,
        req_hp: relato.req_hp,
        req_mp: relato.req_mp,
    };
    resposta::responder_payload_com_tick(escritor, pedido.key_word, sessao_id, 0, &hpmp)?;
    log(
        "info",
        "login",
        &format!(
            "result=useitem sessao={} item={} slot={} hp={} req_hp={} mp={} req_mp={}",
            plano.sessao.get(),
            plano.item_antes.index,
            plano.slot,
            relato.hp,
            relato.req_hp,
            relato.mp,
            relato.req_mp
        ),
    );
    Ok(())
}
