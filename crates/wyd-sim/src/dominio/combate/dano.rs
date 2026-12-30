//! Dano, skill, mana, aparo e pipeline por alvo (`Basedef.cpp`/`_MSG_Attack.cpp`).

use super::critico::GeradorMsvc;
use super::dano_golpe::{dano_de_skill, dano_fisico};
use super::dano_skill::{parry_rate, resolve_parry};
use super::{EntradaDeGolpe, GolpeResolvido};

/// Teto `MAX_DAMAGE` do legado (`Basedef.h:265`).
pub const MAX_DAMAGE: i32 = 1_000_000_000;
pub(super) fn limitar_i32(valor: i64) -> i32 {
    valor.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// `BASE_GetDamage(dam, ac, combat)` (`Basedef.cpp:1265`).
#[must_use]
pub fn base_damage(dam: i32, ac: i32, combat: i32, rng: &mut GeradorMsvc) -> i32 {
    let mut tdam = i64::from(dam) - i64::from(ac / 2);
    let combat = (combat.max(0) / 2).min(7);
    let delta = (12 - combat).max(1).cast_unsigned();
    let rnd = i64::from(rng.intn(delta) as i32 + combat + 99);
    tdam = rnd * tdam / 100;
    if tdam < -50 {
        tdam = 0;
    } else if tdam < 0 {
        tdam += 50;
        tdam /= 7;
    } else if tdam <= 50 {
        tdam = 5 * tdam / 4;
        tdam += 7;
    }
    limitar_i32(tdam.max(1))
}

/// `BASE_GetSkillDamage(dam, ac, combat)` — mitigação de skill (`Basedef.cpp:1486`).
#[must_use]
pub fn base_skill_damage(dam: i32, ac: i32, combat: i32, rng: &mut GeradorMsvc) -> i32 {
    let mut tdam = i64::from(dam) - i64::from(ac / 2);
    let combat = combat.clamp(0, 15);
    let delta = (21 - combat).max(1).cast_unsigned();
    let rnd = i64::from(rng.intn(delta) as i32 + combat + 90);
    tdam = tdam * rnd / 100;
    if tdam < -50 {
        tdam = 0;
    } else if tdam < 0 {
        tdam += 50;
        tdam /= 10;
    } else if tdam <= 45 {
        tdam = 5 * tdam / 4;
        tdam += 5;
    }
    limitar_i32(tdam.max(1))
}

/// Resolve um golpe completo, preservando a ordem das chamadas de RNG.
#[must_use]
pub fn resolver_golpe(rng: &mut GeradorMsvc, entrada: &EntradaDeGolpe) -> GolpeResolvido {
    let caster = &entrada.caster;
    let alvo = &entrada.alvo;
    let mut critico_duplo = entrada.critico_duplo;
    let (mut dam, proc_aereo) = match entrada.habilidade {
        Some(habilidade) if habilidade.causa_dano() => {
            (dano_de_skill(rng, entrada, caster, alvo, &habilidade), 0i64)
        }
        Some(_) => (0i64, 0i64),
        None => {
            let bruto = dano_fisico(rng, entrada, caster, alvo);
            (bruto.dano, bruto.proc_aereo)
        }
    };
    if proc_aereo > 0 {
        critico_duplo |= 4;
    }
    if alvo.e_jogador {
        let skill_index = entrada
            .habilidade
            .map_or(-2, |habilidade| i32::from(habilidade.indice));
        let taxa = parry_rate(
            alvo.destreza,
            alvo.parry_add,
            caster.attack_dex_para_aparo(),
            caster.rsv,
        );
        let aparo = resolve_parry(rng, skill_index, taxa, alvo.rsv & 0x200 != 0);
        if aparo != 0 {
            return GolpeResolvido {
                dano: aparo,
                critico_duplo,
            };
        }
    }
    if !alvo.e_jogador && dam >= 1 {
        dam += i64::from(caster.forca_mob_dano);
    }
    if dam >= i64::from(MAX_DAMAGE) {
        dam = i64::from(MAX_DAMAGE);
    }
    if dam <= 0 {
        return GolpeResolvido {
            dano: limitar_i32(dam),
            critico_duplo,
        };
    }
    if alvo.e_jogador || alvo.cla_quatro {
        if proc_aereo > 0 {
            dam = proc_aereo + (dam >> 2);
        } else {
            dam >>= 2;
        }
    }
    if caster.force_damage != 0 {
        dam = if dam <= 1 {
            i64::from(caster.force_damage)
        } else {
            dam + i64::from(caster.force_damage)
        };
    }
    if caster.pvp_damage != 0 && alvo.e_jogador {
        let extra = if dam <= 1 {
            dam * i64::from(caster.pvp_damage) / 100
        } else {
            dam / 100 * i64::from(caster.pvp_damage)
        };
        dam += extra;
    }
    if alvo.e_jogador {
        if alvo.refletir_dano > 0 {
            dam -= i64::from(alvo.refletir_dano);
        }
        dam = dam.max(1);
        if alvo.refletir_pvp_pct > 0 {
            dam -= dam / 100 * i64::from(alvo.refletir_pvp_pct);
        }
        dam = dam.max(1);
    }
    GolpeResolvido {
        dano: limitar_i32(dam),
        critico_duplo,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dominio::combate::{
        mana_spent, parry_rate, resolve_parry, skill_base_damage, skill_resist_scale, AlvoDeGolpe,
        CasterDeGolpe, HabilidadeDeGolpe,
    };

    fn habilidade(indice: u16, tipo: u8, valor: i32) -> HabilidadeDeGolpe {
        HabilidadeDeGolpe {
            indice,
            mana_spent: 10,
            instance_type: tipo,
            instance_value: valor,
            affect_value: 0,
            passive: false,
            max_target: 1,
            range_tiles: 5,
            aggressive: true,
            target_type: 1,
            party: false,
        }
    }

    #[test]
    fn dano_corpo_a_corpo_reproduz_faixa_e_pisos_do_legado() {
        let mut rng = GeradorMsvc::novo(1);
        // combat 0: fator 99..110%; 10 -> 9..11 -> piso 5*t/4+7 = 18..20.
        let valores: Vec<i32> = (0..8).map(|_| base_damage(10, 0, 0, &mut rng)).collect();
        assert!(valores.iter().all(|v| (18..=20).contains(v)), "{valores:?}");
        // AC mitigado pela metade e piso 1.
        assert_eq!(base_damage(1, 100, 0, &mut GeradorMsvc::novo(1)), 1);
    }

    #[test]
    fn skill_mitiga_com_teto_15_e_resist_escala_150_menos_r() {
        let mut rng = GeradorMsvc::novo(1);
        let valor = base_skill_damage(100, 20, 20, &mut rng);
        assert!(valor >= 90);
        assert_eq!(skill_resist_scale(100, 1, [50, 0, 0, 0], true), 100);
        assert_eq!(skill_resist_scale(100, 2, [50, 0, 0, 0], false), 125);
        assert_eq!(skill_resist_scale(100, 6, [99, 0, 0, 0], true), 100);
    }

    #[test]
    fn skill_base_por_classe_e_canhiao_sephira() {
        let base = CasterDeGolpe {
            classe: 1,
            nivel: 100,
            inteligencia: 300,
            magia: 50,
            especiais: [0, 10, 50, 80],
            ..CasterDeGolpe::default()
        };
        let hab = habilidade(32, 2, 20);
        assert_eq!(
            skill_base_damage(&hab, &base, 0),
            5 * ((4 * 50 + 100) * (10 + 100 + 100 + 20 + 100) / 100) / 4
        );
        let canhao = HabilidadeDeGolpe {
            indice: 97,
            ..habilidade(97, 1, 100)
        };
        let mut caster = base;
        caster.classe = 3;
        assert_eq!(
            skill_base_damage(&canhao, &caster, 0),
            5 * (15 * 100 + 100) / 4
        );
    }

    #[test]
    fn mana_e_aparo_seguem_a_referencia() {
        assert_eq!(mana_spent(100, 20, 100), 80 * (150 * 100 / 100) / 100);
        assert_eq!(parry_rate(0, 0, 0, 0), 1);
        assert_eq!(parry_rate(135, 0, 27, 0), 40);
        assert_eq!(parry_rate(5000, 200, 0, 0), 650);
        let mut rng = GeradorMsvc::novo(1);
        let roll = rng.intn(1000) as i32 + 1;
        let taxa = 40;
        let esperado = if roll < taxa { -3 } else { 0 };
        assert_eq!(
            resolve_parry(&mut GeradorMsvc::novo(1), -2, taxa, false),
            esperado
        );
    }

    #[test]
    fn pipeline_pvp_quarteia_e_proc_aereo_soma_depois_do_quarto() {
        let mut caster = CasterDeGolpe {
            classe: 3,
            dano_atual: 100,
            forca: 10,
            especiais: [0, 0, 0, 10],
            mascara_aprendidas: 1 << 21,
            ..CasterDeGolpe::default()
        };
        let alvo = AlvoDeGolpe {
            e_jogador: true,
            ..AlvoDeGolpe::default()
        };
        let entrada = EntradaDeGolpe {
            caster,
            alvo,
            habilidade: None,
            critico_duplo: 0,
            indice_alvo: 0,
            permite_proc_aereo: true,
            clima: 0,
        };
        let mut rng = GeradorMsvc::novo(1);
        let resultado = resolver_golpe(&mut rng, &entrada);
        assert!(resultado.dano >= 1);
        // Sem crítico, o dano PvP é o quarto do dano físico.
        assert!(resultado.critico_duplo & 2 == 0);
        // Proc forçado: bit 21 e semente que sorteia 0 em %4.
        let mut encontrado = None;
        for semente in 1..200 {
            let mut s = GeradorMsvc::novo(semente);
            let saida = resolver_golpe(&mut s, &entrada);
            if saida.critico_duplo & 4 != 0 {
                encontrado = Some(saida);
                break;
            }
        }
        assert!(encontrado.is_some());
        caster.classe = 0;
        assert_eq!(caster.maestria_mitigacao(), 0);
    }
}
