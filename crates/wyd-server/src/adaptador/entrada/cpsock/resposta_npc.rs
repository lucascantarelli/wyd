//! Montagem do `CreateMob` de NPC a partir de [`NpcPronto`].

use wyd_protocol::payload::CreateMob;

use super::Erro;
use crate::dominio::encodacao::preencher_nome_truncado;
use crate::dominio::npc::NpcPronto;

/// Monta o `CreateMob` de um NPC da cena (`CreateType` normal, sem PK).
///
/// # Errors
///
/// Devolve [`Erro::Frame`] quando o nome não é CP1252.
pub(super) fn create_mob_npc(npc: &NpcPronto) -> Result<CreateMob, Erro> {
    let mut mob_name = [0u8; 16];
    preencher_nome_truncado(&mut mob_name, &npc.nome)
        .map_err(|erro| Erro::Frame(format!("CP1252: {erro}")))?;
    let score = npc.score;
    let pos_x = u16::try_from(npc.posicao.x).unwrap_or(0);
    let pos_y = u16::try_from(npc.posicao.y).unwrap_or(0);
    Ok(CreateMob {
        pos_x,
        pos_y,
        mob_id: npc.mob_id,
        mob_name,
        equip: npc.equip,
        affect: [0; 32],
        guild: 0,
        guild_member_type: 0,
        unknow: [0; 3],
        level: score.level,
        ac: score.ac,
        damage: score.damage,
        merchant: npc.merchant,
        attack_run: score.attack_run,
        direction: score.direction,
        chaos_rate: score.chaos_rate,
        max_hp: score.max_hp,
        max_mp: score.max_mp,
        hp: score.hp,
        mp: score.mp,
        strength: score.strength,
        intelligence: score.intelligence,
        dexterity: score.dexterity,
        constitution: score.constitution,
        create_type: CreateMob::CREATE_NORMAL,
        anct_code: [0; 16],
        tab: [0; 26],
        hold: 0,
    })
}
