//! Handler CPSock de `_MSG_ApplyBonus` (`0x0277`) tipo 2 (Skillmaster).
//!
//! Fonte: `_MSG_ApplyBonus.cpp` (tipo 2) e plano `fase-5-skillmaster-soul.md`.
//! Lê os requisitos fail-closed de `content.item_catalog` 5000..5095 e
//! `content.skill_catalog`; delega a regra pura a `dominio::skill_master`
//! (classe, pontos, 8º/16º/24º slot, ouro, nível, especiais e gate SOUL),
//! persiste em transação e responde `UpdateScore` + `UpdateEtc`. Recusas respondem
//! `MessagePanel` (ID 0) com o texto legado de `Language.txt` quando existe; as
//! recusas sem texto legado seguem só no log.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::npc::{MAX_MOB, MAX_USER};
use crate::dominio::skill_master;

use super::super::conexao::Escritor;
use super::super::resposta;
use super::super::resposta_comercio;
use super::super::resposta_score;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;
use super::client_id;

/// Dados do corpo do pedido tipo 2 já decodificados e o resumo em cena.
pub(super) struct PedidoDeSkill<'a> {
    /// `Detail` (`5000..=5095`, ou `5102` para o gate SOUL).
    pub detail: i16,
    /// `TargetID` do fio.
    pub target_id: u16,
    /// Resumo atual do personagem em cena.
    pub personagem: &'a PersonagemResumo,
}

pub(super) fn tratar(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    cena: &CentralDeCena,
    key_word: u8,
    pedido: PedidoDeSkill<'_>,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    let PedidoDeSkill {
        detail,
        target_id,
        personagem,
    } = pedido;
    if personagem.hp <= 0 {
        logar_recusa(sessao, detail, target_id, "morto");
        return Ok(());
    }
    if !(MAX_USER..MAX_MOB).contains(&target_id) {
        log(
            "info",
            "login",
            &format!(
                "result=applybonus_ignorado sessao={} tipo=2 detail={detail} target={target_id} motivo=target_fora_da_faixa",
                sessao.get()
            ),
        );
        return Ok(());
    }
    let dados = match sessoes.dados_de_skill_master(detail) {
        Ok(dados) => dados,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=applybonus_recusado sessao={} tipo=2 detail={detail} target={target_id} motivo=falha_leitura_skill erro={erro}",
                    sessao.get()
                ),
            );
            return Ok(());
        }
    };
    let plano = skill_master::aplicar_aprendizado(personagem, detail, dados.as_ref());
    let plano = match plano {
        Ok(plano) => plano,
        Err(recusa) => {
            logar_recusa(sessao, detail, target_id, recusa.como_str());
            if let Some(texto) = recusa.mensagem_cliente() {
                resposta::responder_mensagem_painel(escritor, key_word, &texto)?;
            }
            return Ok(());
        }
    };
    if let Err(erro) = sessoes.aplicar_skill(
        sessao,
        aberta.account_id,
        plano.depois.character_id,
        &plano.alteracao,
    ) {
        log(
            "warn",
            "login",
            &format!(
                "result=applybonus_persistencia_recusada sessao={} personagem={} tipo=2 erro={erro}",
                sessao.get(),
                plano.depois.character_id.get()
            ),
        );
        if matches!(
            erro,
            ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
        ) {
            return Err(Erro::Persistencia(format!(
                "applybonus skill incerto: {erro}"
            )));
        }
        return Ok(());
    }
    let Some(depois) = cena.aplicar_bonus_em_cena(sessao, &plano.depois) else {
        log(
            "warn",
            "login",
            &format!(
                "result=applybonus_cena_ausente sessao={} personagem={}",
                sessao.get(),
                plano.depois.character_id.get()
            ),
        );
        return Ok(());
    };
    resposta_score::responder_update_score(escritor, key_word, client_id(sessao), &depois)?;
    cena.anunciar_score_aos_observadores(sessao, resposta_score::update_score_de(&depois));
    resposta_comercio::responder_update_etc(escritor, key_word, client_id(sessao), &depois)?;
    log(
        "info",
        "login",
        &format!(
            "result=applybonus sessao={} personagem={} tipo=2 skill_bonus={} learned_skill_mask={} coin={}",
            sessao.get(),
            depois.character_id.get(),
            depois.skill_bonus,
            depois.learned_skill_mask,
            depois.coin
        ),
    );
    Ok(())
}

fn logar_recusa(sessao: SessionId, detail: i16, target_id: u16, motivo: &str) {
    log(
        "warn",
        "login",
        &format!(
            "result=applybonus_recusado sessao={} tipo=2 detail={detail} target={target_id} motivo={motivo}",
            sessao.get()
        ),
    );
}
