//! Acúmulo de recompensas de vários abates para um membro da equipe.

use std::collections::hash_map::Entry;
use std::collections::HashMap;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::recompensa::CharacterRewardSave;

pub(super) fn acumular_em(
    destino: &mut HashMap<SessionId, CharacterRewardSave>,
    sessao: SessionId,
    nova: CharacterRewardSave,
) {
    match destino.entry(sessao) {
        Entry::Vacant(vazio) => {
            vazio.insert(nova);
        }
        Entry::Occupied(mut ocupado) => {
            let acumulada = ocupado.get_mut();
            acumulada.exp_after = nova.exp_after;
            acumulada.level_after = nova.level_after;
            acumulada.coin_after = nova.coin_after;
            acumulada.items.extend(nova.items);
            if nova.equip.is_some() {
                acumulada.equip = nova.equip;
            }
            if nova.chaos.is_some() {
                acumulada.chaos = nova.chaos;
            }
        }
    }
}
