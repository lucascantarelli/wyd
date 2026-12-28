//! Adaptação de [`PersonagemResumo`] para a fórmula de golpe do `wyd-sim`.
//!
//! Usa somente campos já persistidos (`CurrentScore`, atributos, máscara de
//! skills, resistências). Contribuições que ainda dependem de catálogo de
//! efeitos de item/affect (`WeaponDamage`, `Parry`, `ReflectDamage`, `ForceDamage`,
//! `PvPDamage`) entram zeradas e ficam registradas como `H` até a frente de
//! item/affect; o cálculo já aceita os campos quando a fonte existir.

use wyd_sim::dominio::combate::{mana_spent, AlvoDeGolpe, CasterDeGolpe, HabilidadeDeGolpe};

use crate::modelo::personagem::PersonagemResumo;

/// Motivo pelo qual a skill não pode ser resolvida no ataque atual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecusaDeHabilidade {
    /// `Passive = 1` não pode ser conjurada.
    Passiva,
    /// Skill de outra classe no bloco base (`indice / 24 <= 3`).
    ClasseErrada,
    /// Bit `1 << (indice % 24)` ausente em `LearnedSkill`.
    NaoAprendida,
    /// Habilidade sem dano direto (cura, buff, controle, invocação).
    SemDano,
}

/// Converte o resumo persistido no atacante esperado pela fórmula.
#[must_use]
pub fn caster_de_personagem(personagem: &PersonagemResumo) -> CasterDeGolpe {
    let nivel = if personagem.current_score.level > 0 {
        personagem.current_score.level
    } else {
        personagem.level
    };
    let mascara = u32::try_from(personagem.learned_skill_mask & 0xFFFF_FFFF).unwrap_or(0);
    CasterDeGolpe {
        classe: personagem.class,
        nivel,
        forca: i32::from(personagem.current_score.strength),
        inteligencia: i32::from(personagem.current_score.intelligence),
        destreza: i32::from(personagem.current_score.dexterity),
        dano_atual: personagem.current_score.damage,
        magia: personagem.magic,
        especiais: personagem.special.map(i32::from),
        critico: i32::from(personagem.critical),
        mascara_aprendidas: mascara,
        attack_run: personagem.current_score.attack_run,
        save_mana: i32::from(personagem.save_mana),
        weapon_damage: 0,
        mp_atual: personagem.mp,
        hp_atual: personagem.hp,
        rsv: 0,
        forca_mob_dano: 0,
        force_damage: 0,
        pvp_damage: 0,
    }
}

/// Converte o resumo persistido no alvo esperado pela fórmula.
///
/// Na cena atual todo alvo é outra sessão de jogador (`e_jogador = true`).
#[must_use]
pub fn alvo_de_personagem(personagem: &PersonagemResumo) -> AlvoDeGolpe {
    AlvoDeGolpe {
        classe: personagem.class,
        ac: personagem.current_score.ac,
        destreza: i32::from(personagem.current_score.dexterity),
        resistencias: personagem.resist,
        e_jogador: true,
        cla_quatro: false,
        parry_add: 0,
        rsv: 0,
        refletir_dano: 0,
        refletir_pvp_pct: 0,
    }
}

/// Valida classe, passividade, máscara de aprendidas e tipo ofensivo da skill.
///
/// O gate de classe só vale para `indice / 24 <= 3`; o bloco Sephira/shared
/// (`96+`) usa o mesmo bit `indice % 24` sem restrição de classe. O item 746
/// na célula do cast (skill 97) ainda não tem grid no servidor e fica `H`.
///
/// # Errors
///
/// Devolve [`RecusaDeHabilidade`] na primeira regra violada.
pub fn validar_habilidade(
    caster: &CasterDeGolpe,
    habilidade: &HabilidadeDeGolpe,
) -> Result<(), RecusaDeHabilidade> {
    if habilidade.passive {
        return Err(RecusaDeHabilidade::Passiva);
    }
    let bloco = i32::from(habilidade.indice) / 24;
    if bloco <= 3 && bloco != i32::from(caster.classe) {
        return Err(RecusaDeHabilidade::ClasseErrada);
    }
    if !caster.aprendeu(habilidade.indice) {
        return Err(RecusaDeHabilidade::NaoAprendida);
    }
    if !habilidade.causa_dano() {
        return Err(RecusaDeHabilidade::SemDano);
    }
    Ok(())
}

/// Custo de MP da skill (`BASE_GetManaSpent`) pela árvore `(indice % 24) / 8 + 1`.
#[must_use]
pub fn custo_de_skill(caster: &CasterDeGolpe, habilidade: &HabilidadeDeGolpe) -> i32 {
    let kind = i32::from((habilidade.indice % 24) / 8) + 1;
    mana_spent(
        i32::from(habilidade.mana_spent),
        caster.save_mana,
        caster.especial_da_arvore(kind),
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::personagem::{PersonagemResumo, ScoreResumo};

    fn habilidade(indice: u16, instance_type: u8) -> HabilidadeDeGolpe {
        HabilidadeDeGolpe {
            indice,
            mana_spent: 10,
            instance_type,
            instance_value: 10,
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
    fn gates_de_classe_aprendida_e_dano_da_skill() {
        let mut caster = CasterDeGolpe {
            classe: 3,
            especiais: [0, 10, 20, 30],
            mascara_aprendidas: (1 << 0) | (1 << 7) | (1 << 21),
            ..CasterDeGolpe::default()
        };
        assert_eq!(
            validar_habilidade(&caster, &habilidade(7, 1)),
            Err(RecusaDeHabilidade::ClasseErrada)
        );
        assert_eq!(
            validar_habilidade(&caster, &habilidade(72, 6)),
            Err(RecusaDeHabilidade::SemDano)
        );
        assert_eq!(validar_habilidade(&caster, &habilidade(72, 1)), Ok(()));
        assert_eq!(
            validar_habilidade(&caster, &habilidade(0, 1)),
            Err(RecusaDeHabilidade::ClasseErrada)
        );
        caster.classe = 0;
        caster.mascara_aprendidas = 0;
        assert_eq!(
            validar_habilidade(&caster, &habilidade(8, 1)),
            Err(RecusaDeHabilidade::NaoAprendida)
        );
        let passiva = HabilidadeDeGolpe {
            passive: true,
            ..habilidade(8, 1)
        };
        assert_eq!(
            validar_habilidade(&caster, &passiva),
            Err(RecusaDeHabilidade::Passiva)
        );
    }

    #[test]
    fn sephira_ignora_bloco_de_classe_e_usa_bit_modulo_24() {
        let caster = CasterDeGolpe {
            classe: 1,
            mascara_aprendidas: 1 << (97 % 24),
            ..CasterDeGolpe::default()
        };
        assert_eq!(validar_habilidade(&caster, &habilidade(97, 1)), Ok(()));
        let caster200 = CasterDeGolpe {
            classe: 0,
            mascara_aprendidas: 1 << (200 % 24),
            ..CasterDeGolpe::default()
        };
        assert_eq!(validar_habilidade(&caster200, &habilidade(200, 1)), Ok(()));
    }

    #[test]
    fn custo_usa_save_mana_e_arvore() {
        let caster = CasterDeGolpe {
            save_mana: 20,
            especiais: [0, 100, 0, 0],
            ..CasterDeGolpe::default()
        };
        assert_eq!(custo_de_skill(&caster, &habilidade(2, 1)), 12);
    }

    #[test]
    fn resumo_persistido_vira_atacante_e_alvo() {
        let p = PersonagemResumo {
            class: 0,
            level: 25,
            magic: 40,
            critical: 12,
            save_mana: 5,
            special: [1, 2, 3, 4],
            learned_skill_mask: (1 << 14) | (1 << 24),
            resist: [10, 20, 30, 40],
            current_score: ScoreResumo {
                level: 25,
                damage: 77,
                ac: 8,
                strength: 30,
                intelligence: 10,
                dexterity: 50,
                attack_run: 0x52,
                ..ScoreResumo::default()
            },
            ..PersonagemResumo::default()
        };
        let caster = caster_de_personagem(&p);
        assert_eq!(
            (caster.classe, caster.nivel, caster.dano_atual),
            (0, 25, 77)
        );
        assert_eq!(caster.especiais, [1, 2, 3, 4]);
        assert_eq!(caster.maestria_mitigacao(), 0);
        assert_eq!(caster.attack_dex_para_aparo(), 50 / 5 + 100);
        let alvo = alvo_de_personagem(&p);
        assert_eq!((alvo.ac, alvo.destreza, alvo.e_jogador), (8, 50, true));
        assert_eq!(alvo.resistencias, [10, 20, 30, 40]);
    }
}
