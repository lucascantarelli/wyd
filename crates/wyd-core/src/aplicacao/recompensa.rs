//! Caso de uso da recompensa ao matar (`SaveCharacterReward`).
//!
//! O core valida a forma (EXP pode cair sem mudar o nível, nível/ouro monotônicos,
//! slots e itens da mochila, pelo menos uma mudança) e a sessão viva com o personagem
//! selecionado; o adaptador reforça o CAS na transação. A queda de EXP cobre a
//! penalidade de morte (`G-03`), sempre com o nível preservado.

use std::collections::HashSet;

use crate::modelo::id::{AccountId, CharacterId, SessionId};
use crate::modelo::personagem::ItemResumo;
use crate::modelo::recompensa::{
    BonusDeNivel, CarryItemChange, ChaosSave, CharacterRewardSave, EquipItemChange,
};
use crate::modelo::sessao::{CommitReceipt, Operacao, UnitOfWork};
use crate::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};

use super::comercio::item_valido;
use super::sessao::{executar, Releitura};

const MAX_SLOT_MOCHILA: u8 = 63;
const MAX_SLOT_EQUIP: u8 = 15;
const MAX_NIVEL: i32 = 400;
const CP_MIN: i16 = -75;
const CP_MAX: i16 = 75;
const MAX_CUR_KILL: u8 = 200;
const MAX_TOT_KILL: u16 = 32_767;

/// Grava EXP, nível, ouro e drops do personagem selecionado na sessão viva.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// selecionou outro personagem; `InvariantViolation::Other` para recompensa
/// malformada; e os erros de leitura/commit do adaptador.
pub fn salvar_recompensa_personagem<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    save: CharacterRewardSave,
) -> Result<CommitReceipt, StoreError> {
    if !recompensa_valida(&save) {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    let sessao = repositorio
        .load_session(session_id)?
        .ok_or(StoreError::NotFound)?;
    if sessao.account_id != account_id {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::SessionAccountMismatch,
        ));
    }
    if !sessao.esta_viva() || sessao.character_id != Some(character_id) {
        return Err(StoreError::VersionConflict);
    }
    let unidade = UnitOfWork::nova(Operacao::SaveCharacterReward {
        session_id,
        account_id,
        character_id,
        save,
    });
    executar(
        repositorio,
        unidade,
        Releitura::SessaoEPersonagem {
            session_id,
            character_id,
            account_id,
        },
    )
}

fn recompensa_valida(save: &CharacterRewardSave) -> bool {
    if save.exp_expected < 0
        || save.exp_after < 0
        || (save.exp_after < save.exp_expected && save.level_after != save.level_expected)
        || save.coin_expected < 0
        || save.coin_after < save.coin_expected
        || !(1..=MAX_NIVEL).contains(&save.level_expected)
        || save.level_after < save.level_expected
        || save.level_after > MAX_NIVEL
        || save.items.len() > 64
    {
        return false;
    }
    if save
        .chaos
        .as_ref()
        .is_some_and(|chaos| !chaos_valido(chaos))
    {
        return false;
    }
    if save
        .equip
        .as_ref()
        .is_some_and(|mudanca| !equip_valido(mudanca))
    {
        return false;
    }
    if save
        .bonus_de_nivel
        .as_ref()
        .is_some_and(|bonus| save.level_after <= save.level_expected || !bonus_valido(bonus))
    {
        return false;
    }
    let mudou_chaos = save.chaos.as_ref().is_some_and(ChaosSave::mudou);
    if save.exp_after == save.exp_expected
        && save.level_after == save.level_expected
        && save.coin_after == save.coin_expected
        && save.items.is_empty()
        && save.equip.is_none()
        && !mudou_chaos
    {
        return false;
    }
    let mut slots = HashSet::with_capacity(save.items.len());
    save.items.iter().all(|mudanca| {
        mudanca.slot <= MAX_SLOT_MOCHILA && slots.insert(mudanca.slot) && mudanca_valida(mudanca)
    })
}

fn bonus_valido(bonus: &BonusDeNivel) -> bool {
    [
        (bonus.score_bonus_expected, bonus.score_bonus_after),
        (bonus.special_bonus_expected, bonus.special_bonus_after),
        (bonus.skill_bonus_expected, bonus.skill_bonus_after),
        (bonus.base_ac_expected, bonus.base_ac_after),
        (bonus.current_ac_expected, bonus.current_ac_after),
    ]
    .into_iter()
    .all(|(expected, after)| expected >= 0 && after >= expected)
}

fn chaos_valido(chaos: &ChaosSave) -> bool {
    (CP_MIN..=CP_MAX).contains(&chaos.cp_expected)
        && (CP_MIN..=CP_MAX).contains(&chaos.cp_after)
        && chaos.cur_kill_expected <= MAX_CUR_KILL
        && chaos.cur_kill_after <= MAX_CUR_KILL
        && chaos.tot_kill_expected <= MAX_TOT_KILL
        && chaos.tot_kill_after <= MAX_TOT_KILL
}

fn transicao_valida(esperado: Option<ItemResumo>, depois: Option<ItemResumo>) -> bool {
    match (esperado, depois) {
        (None, Some(depois)) => item_valido(&depois),
        (Some(antes), None) => item_valido(&antes),
        (Some(antes), Some(depois)) => {
            item_valido(&antes) && item_valido(&depois) && antes != depois
        }
        (None, None) => false,
    }
}

fn mudanca_valida(mudanca: &CarryItemChange) -> bool {
    transicao_valida(mudanca.expected_item, mudanca.after_item)
}

fn equip_valido(mudanca: &EquipItemChange) -> bool {
    mudanca.slot <= MAX_SLOT_EQUIP && transicao_valida(mudanca.expected_item, mudanca.after_item)
}
