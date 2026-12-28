//! Resposta `_MSG_UpdateScore` (`0x0336`) a partir do resumo do personagem.
//!
//! Compartilha a montagem entre o `Restart` (HP restaurado) e o level-up da
//! recompensa do abate. `HEADER.ID = client_id`; reutiliza `score_corrente` da
//! seleção para nível 0-based, merchant da classe e HP/MP correntes.

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::UpdateScore;

use super::conexao::Escritor;
use super::resposta::responder_payload_com_tick;
use super::resposta_selecao::{resist_para_wire, score_corrente, u8_de_i16};
use super::Erro;

pub(super) fn update_score_de(personagem: &PersonagemResumo) -> UpdateScore {
    let score = score_corrente(personagem);
    UpdateScore {
        level: score.level,
        ac: score.ac,
        damage: score.damage,
        merchant: score.merchant,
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
        special: score.special,
        critical: u8_de_i16(personagem.critical),
        save_mana: u8_de_i16(personagem.save_mana),
        affect: [0; 32],
        guild: 0,
        guild_level: 0,
        resist: resist_para_wire(personagem.resist),
        curr_hp: personagem.hp,
        curr_mp: personagem.mp,
        magic: personagem.magic,
        tail: [0xCC; 4],
    }
}

pub(super) fn responder_update_score(
    escritor: &Escritor,
    key_word: u8,
    client_id: u16,
    personagem: &PersonagemResumo,
) -> Result<(), Erro> {
    responder_payload_com_tick(
        escritor,
        key_word,
        client_id,
        0,
        &update_score_de(personagem),
    )
}
