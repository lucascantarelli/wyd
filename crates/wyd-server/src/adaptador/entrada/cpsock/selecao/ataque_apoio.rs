//! Apoio do handler de ataque: persistência do chaos, ack de morte, recusa e
//! respostas da recompensa no level-up.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};

use super::super::conexao::Escritor;
use super::super::resposta;
use super::super::resposta_comercio;
use super::super::resposta_motion;
use super::super::resposta_score;
use super::super::servidor::log;
use super::super::visibilidade::{CentralDeCena, RelatoDeAtaque};
use super::super::Erro;

pub(super) fn u16_coordenada(valor: i32) -> u16 {
    u16::try_from(valor.clamp(0, i32::from(u16::MAX))).unwrap_or(0)
}

/// Responde a recompensa visível do abate: no level-up envia `UpdateScore`,
/// `Motion(14,3)` e `CreateMob` normal do próprio personagem antes do
/// `UpdateEtc` e dos `SendItem` dos drops; o `CreateMob` também é multicast aos
/// observadores com a sessão na vista.
pub(super) fn responder_recompensa(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    sessao_id: u16,
    resumo: &PersonagemResumo,
    save: &CharacterRewardSave,
    cena: &CentralDeCena,
) -> Result<(), Erro> {
    let visivel = save.level_after != save.level_expected
        || save.exp_after != save.exp_expected
        || save.coin_after != save.coin_expected
        || !save.items.is_empty();
    if !visivel {
        return Ok(());
    }
    if save.level_after > save.level_expected {
        resposta_score::responder_update_score(escritor, key_word, sessao_id, resumo)?;
        resposta_motion::responder_motion_level_up(escritor, key_word, sessao_id)?;
        let mob = cena.create_mob_normal(sessao, resumo)?;
        resposta::responder_create_mob(escritor, key_word, &mob)?;
        cena.multicast_create_mob_level_up(sessao, &mob);
    }
    resposta_comercio::responder_update_etc(escritor, key_word, sessao_id, resumo)?;
    for mudanca in &save.items {
        if let Some(item) = mudanca.after_item {
            resposta_comercio::responder_send_item_carry(
                escritor,
                key_word,
                sessao_id,
                i16::from(mudanca.slot),
                item,
                resumo.class,
            )?;
        }
    }
    Ok(())
}

pub(super) fn resposta_recusada(sessao: SessionId, motivo: &'static str) {
    log(
        "warn",
        "login",
        &format!(
            "result=ataque_recusado sessao={} motivo={motivo}",
            sessao.get()
        ),
    );
}

/// Grava o chaos das vítimas jogadoras e libera o ack de morte só depois do
/// HP 0 e do chaos persistidos. Devolve o primeiro erro incerto, se houver.
pub(super) fn persistir_chaos_e_acks(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
    sessao: SessionId,
    relato: &RelatoDeAtaque,
) -> Option<ErroSessaoPersistida> {
    let mut incerto = None;
    for alvo in &relato.chaos_vitimas {
        let Some(save) = alvo.save.as_ref() else {
            continue;
        };
        if let Err(erro) =
            sessoes.persistir_recompensa(alvo.sessao, alvo.conta, alvo.personagem, save)
        {
            log(
                "warn",
                "login",
                &format!(
                    "result=ataque_chaos_recusado sessao={} alvo_sessao={} personagem={} erro={erro}",
                    sessao.get(),
                    alvo.sessao.get(),
                    alvo.personagem.get()
                ),
            );
            if matches!(
                erro,
                ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
            ) && incerto.is_none()
            {
                incerto = Some(erro);
            }
        }
    }
    for alvo in &relato.atingidos {
        if alvo.hp <= 0 {
            cena.enviar_ack_de_morte(alvo.sessao);
        }
    }
    incerto
}
