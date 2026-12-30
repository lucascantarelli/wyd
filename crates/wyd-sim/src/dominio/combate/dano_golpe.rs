//! Dano físico e de skill por alvo (`_MSG_Attack.cpp`).

use super::critico::GeradorMsvc;
use super::dano::{base_damage, base_skill_damage, limitar_i32};
use super::dano_skill::{skill_base_damage, skill_resist_scale};
use super::{CasterDeGolpe, EntradaDeGolpe, HabilidadeDeGolpe};

/// Marcador interno do dano extra do proc de Lâmina Aérea (para perfuração PvP).
pub(super) struct DanoBruto {
    pub(super) dano: i64,
    pub(super) proc_aereo: i64,
}

pub(super) fn dano_fisico(
    rng: &mut GeradorMsvc,
    entrada: &EntradaDeGolpe,
    caster: &CasterDeGolpe,
    alvo: &super::AlvoDeGolpe,
) -> DanoBruto {
    let master = caster.maestria_mitigacao();
    let mut dam = i64::from(caster.dano_atual);
    if entrada.critico_duplo & 2 != 0 {
        let mult = if alvo.e_jogador {
            i64::from(rng.intn(2) as i32 + 13)
        } else {
            i64::from(rng.intn(2) as i32 + 15)
        };
        dam = mult * dam / 10;
    }
    let ac = if alvo.e_jogador {
        alvo.ac.saturating_mul(3)
    } else {
        alvo.ac
    };
    dam = i64::from(base_damage(limitar_i32(dam), ac, master, rng));
    let mut proc_aereo = 0i64;
    if entrada.indice_alvo == 0
        && entrada.permite_proc_aereo
        && caster.classe == 3
        && caster.mascara_aprendidas & (1 << 21) != 0
        && rng.intn(4) == 0
    {
        let bruto = caster.especial_da_arvore(3) + caster.forca;
        let mut extra = base_damage(bruto, alvo.ac, master, rng);
        if extra > 0 {
            extra /= 2;
        }
        extra = extra.max(60);
        proc_aereo = i64::from(extra);
        dam += proc_aereo;
    }
    if entrada.critico_duplo & 1 != 0 {
        dam *= 2;
    }
    DanoBruto {
        dano: dam,
        proc_aereo,
    }
}

pub(super) fn dano_de_skill(
    rng: &mut GeradorMsvc,
    entrada: &EntradaDeGolpe,
    caster: &CasterDeGolpe,
    alvo: &super::AlvoDeGolpe,
    habilidade: &HabilidadeDeGolpe,
) -> i64 {
    let master = caster.maestria_mitigacao();
    let mut dam = i64::from(skill_base_damage(habilidade, caster, entrada.clima));
    if habilidade.indice == 22 {
        let def = if alvo.e_jogador {
            alvo.ac.saturating_mul(3)
        } else {
            alvo.ac
        };
        let mut golpe = base_skill_damage(limitar_i32(dam), def, master, rng);
        golpe = golpe
            .saturating_add(caster.mp_atual)
            .saturating_add(caster.inteligencia / 2);
        return i64::from(golpe);
    }
    if habilidade.indice == 79 {
        let ac = if alvo.e_jogador {
            alvo.ac.saturating_mul(3)
        } else {
            alvo.ac
        };
        let mut golpe = base_damage(limitar_i32(dam), ac, master, rng);
        if golpe > 0 {
            golpe /= 2;
        }
        return i64::from(golpe);
    }
    let mut def = if alvo.e_jogador {
        alvo.ac.saturating_mul(2)
    } else {
        alvo.ac
    };
    if alvo.classe == 1 {
        def = (def * 3) / 2;
    }
    let mut golpe = base_skill_damage(limitar_i32(dam), def, master, rng);
    golpe = skill_resist_scale(
        golpe,
        habilidade.instance_type,
        alvo.resistencias,
        alvo.e_jogador,
    );
    if habilidade.indice == 30 {
        golpe = golpe.saturating_add(caster.hp_atual);
    }
    if habilidade.indice == 22 {
        golpe = golpe
            .saturating_add(caster.mp_atual)
            .saturating_add(caster.inteligencia / 2);
    }
    dam = i64::from(golpe);
    dam
}
