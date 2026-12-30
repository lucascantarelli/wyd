//! Montagem dos ajustes de GM a partir dos valores recebidos e do personagem em cena.

use wyd_core::modelo::gm::{GmAjuste, GmMudancaDeItem};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_sim::dominio::progressao::ExpTable;

use crate::dominio::gm::CampoGm;
use crate::dominio::progressao::curva_mortal;

fn i64_para_i32(valor: i64) -> Option<i32> {
    i32::try_from(valor).ok()
}

fn i64_para_i16(valor: i64) -> Option<i16> {
    i16::try_from(valor).ok()
}

/// Converte `+set <campo> <valor>` em ajuste absoluto validado.
///
/// # Errors
///
/// Devolve o texto de painel quando o valor sai da faixa do campo.
pub(super) fn de_set(
    campo: CampoGm,
    valor: i64,
    personagem: &PersonagemResumo,
) -> Result<GmAjuste, &'static str> {
    let mut ajuste = GmAjuste::default();
    match campo {
        CampoGm::Level => {
            if !(1..=400).contains(&valor) {
                return Err("GM: level fora de 1..400");
            }
            let level = i64_para_i32(valor).ok_or("GM: level fora de 1..400")?;
            ajuste.level = Some(level);
            ajuste.exp = u16::try_from(valor)
                .ok()
                .and_then(|nivel| curva_mortal().exp_for_level(nivel))
                .and_then(|exp| i64::try_from(exp).ok());
        }
        CampoGm::Exp => {
            if !(0..=4_100_000_000).contains(&valor) {
                return Err("GM: exp fora de faixa");
            }
            ajuste.exp = Some(valor);
        }
        CampoGm::Coin => {
            if !(0..=9_999_999_999).contains(&valor) {
                return Err("GM: coin fora de faixa");
            }
            ajuste.coin = Some(valor);
        }
        CampoGm::Hp => {
            let hp = i64_para_i32(valor).ok_or("GM: hp invalido")?;
            ajuste.hp = Some(hp.min(personagem.hp_max).max(0));
        }
        CampoGm::Mp => {
            let mp = i64_para_i32(valor).ok_or("GM: mp invalido")?;
            ajuste.mp = Some(mp.min(personagem.mp_max).max(0));
        }
        CampoGm::Magic => {
            ajuste.magic = Some(i64_para_i32(valor).ok_or("GM: magic invalido")?);
        }
        CampoGm::Learned => {
            if !(0..=4_294_967_295).contains(&valor) {
                return Err("GM: learned fora de faixa");
            }
            ajuste.learned_skill_mask = Some(valor);
        }
        CampoGm::SkillBonus => {
            ajuste.skill_bonus = Some(i64_para_i32(valor).ok_or("GM: valor invalido")?)
        }
        CampoGm::ScoreBonus => {
            ajuste.score_bonus = Some(i64_para_i32(valor).ok_or("GM: valor invalido")?)
        }
        CampoGm::SpecialBonus => {
            ajuste.special_bonus = Some(i64_para_i32(valor).ok_or("GM: valor invalido")?)
        }
        CampoGm::Critical => {
            if valor > 255 {
                return Err("GM: critical fora de 0..255");
            }
            ajuste.critical = Some(i64_para_i16(valor).ok_or("GM: critical invalido")?);
        }
        CampoGm::SaveMana => {
            if valor > 255 {
                return Err("GM: save_mana fora de 0..255");
            }
            ajuste.save_mana = Some(i64_para_i16(valor).ok_or("GM: save_mana invalido")?);
        }
        CampoGm::Str => ajuste.strength = Some(i64_para_i16(valor).ok_or("GM: str invalido")?),
        CampoGm::Int => ajuste.intelligence = Some(i64_para_i16(valor).ok_or("GM: int invalido")?),
        CampoGm::Dex => ajuste.dexterity = Some(i64_para_i16(valor).ok_or("GM: dex invalido")?),
        CampoGm::Con => ajuste.constitution = Some(i64_para_i16(valor).ok_or("GM: con invalido")?),
        CampoGm::Ac => ajuste.ac = Some(i64_para_i32(valor).ok_or("GM: ac invalido")?),
        CampoGm::Damage => ajuste.damage = Some(i64_para_i32(valor).ok_or("GM: damage invalido")?),
        CampoGm::AttackRun => {
            if valor > 255 {
                return Err("GM: attack_run fora de 0..255");
            }
            ajuste.attack_run = Some(i64_para_i16(valor).ok_or("GM: attack_run invalido")?);
        }
        CampoGm::Cp => {
            if !(-75..=75).contains(&valor) {
                return Err("GM: cp fora de -75..75");
            }
            ajuste.cp = Some(i64_para_i16(valor).ok_or("GM: cp invalido")?);
        }
        CampoGm::Special1 | CampoGm::Special2 | CampoGm::Special3 | CampoGm::Special4 => {
            let indice = match campo {
                CampoGm::Special1 => 0,
                CampoGm::Special2 => 1,
                CampoGm::Special3 => 2,
                _ => 3,
            };
            let mut especiais = [
                i32::from(personagem.special[0]),
                i32::from(personagem.special[1]),
                i32::from(personagem.special[2]),
                i32::from(personagem.special[3]),
            ];
            especiais[indice] = i64_para_i32(valor).ok_or("GM: special invalido")?;
            ajuste.special = Some(especiais);
        }
    }
    Ok(ajuste)
}

/// Monta a adição de item na primeira vaga livre da mochila (`Carry[64]`).
///
/// # Errors
///
/// Devolve o texto de painel quando a mochila está cheia.
pub(super) fn de_item(
    index: i16,
    qty: i32,
    personagem: &PersonagemResumo,
) -> Result<GmAjuste, &'static str> {
    let Some(slot) = personagem.carry.iter().position(|item| item.index == 0) else {
        return Err("GM: mochila cheia");
    };
    let item = ItemResumo {
        index,
        qty,
        ..ItemResumo::VAZIO
    };
    Ok(GmAjuste {
        item: Some(GmMudancaDeItem {
            slot: u8::try_from(16 + slot).map_err(|_| "GM: slot invalido")?,
            expected: None,
            after: Some(item),
        }),
        ..Default::default()
    })
}
