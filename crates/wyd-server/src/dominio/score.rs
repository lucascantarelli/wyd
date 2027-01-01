//! `BASE_GetCurrentScore` em Rust: score corrente a partir do score-base, equipamento e refino.
//!
//! O cálculo segue `Source/Code/Basedef.cpp` (`BASE_GetCurrentScore`,
//! `BASE_GetItemAbility`, `BASE_GetMobAbility` e `BASE_GetHpMp`). Não há estado:
//! recebe o resumo persistido e devolve um `ScoreResumo` novo.
//!
//! Limites conhecidos desta etapa: bônus de balanceamento por skill aprendida e
//! efeitos de aura/poção entram nas fases seguintes; aqui ficam base + itens + refino.

use wyd_core::modelo::adicionais::{
    desempacotar, EF_AC, EF_ACADD, EF_ACADD2, EF_ATTSPEED, EF_CON, EF_CRITICAL, EF_CRITICAL2,
    EF_DAMAGE, EF_DAMAGE2, EF_DEX, EF_HP, EF_HPADD, EF_HPADD2, EF_INT, EF_MAGIC, EF_MAGICADD,
    EF_MP, EF_MPADD, EF_MPADD2, EF_REGENHP, EF_REGENMP, EF_RESIST1, EF_RESIST2, EF_RESIST3,
    EF_RESIST4, EF_RESISTALL, EF_RUNSPEED, EF_SAVEMANA, EF_SPECIAL1, EF_SPECIAL2, EF_SPECIAL3,
    EF_SPECIAL4, EF_SPECIALALL, EF_STR,
};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo, ScoreResumo};

const MAX_HP: i32 = 65_535;
const MAX_MP: i32 = 65_535;

/// Parâmetros oficiais da classe: `(base_hp, base_mp, inc_hp, inc_mp, [str, int, dex, con])`.
/// Lido de `BaseSIDCHM` e `g_pIncrementHp`/`g_pIncrementMp` (TK, Foema, BM, Huntress).
const CLASSES: [(i32, i32, i32, i32, [i32; 4]); 4] = [
    (80, 45, 3, 1, [8, 4, 7, 6]),
    (60, 65, 1, 3, [5, 8, 5, 5]),
    (70, 55, 1, 2, [6, 6, 9, 5]),
    (75, 60, 2, 1, [8, 9, 13, 6]),
];

/// Atributos iniciais oficiais (`BaseSIDCHM[classe]`) para a fórmula de pontos livres.
#[must_use]
pub(crate) fn atributos_base(classe: i16) -> Option<[i32; 4]> {
    usize::try_from(classe)
        .ok()
        .and_then(|indice| CLASSES.get(indice))
        .map(|(_hp, _mp, _inc_hp, _inc_mp, atributos)| *atributos)
}

/// Diz se o resumo tem um score-base persistido que justifica recalcular.
///
/// Fixtures antigas de teste só preenchem `current_score` (base zerado); nesses
/// casos o score corrente é devolvido como está para não quebrar o contrato.
#[must_use]
pub fn tem_base(p: &PersonagemResumo) -> bool {
    p.base_score.level > 0 && (p.base_score.ac != 0 || p.base_score.damage != 0)
}

fn parametros(classe: i16) -> Option<(i32, i32, i32, i32, i32, i32)> {
    usize::try_from(classe)
        .ok()
        .and_then(|i| CLASSES.get(i).copied())
        .map(|(base_hp, base_mp, inc_hp, inc_mp, atributos)| {
            (base_hp, base_mp, atributos[3], atributos[1], inc_hp, inc_mp)
        })
}

/// Valor de um efeito em um item, já com o multiplicador de refino `(sanc + 10) / 10`.
fn valor_do_item(item: &ItemResumo, codigo: u8) -> i32 {
    if item.index == 0 {
        return 0;
    }
    let bruto: i32 = desempacotar(item.flags)
        .iter()
        .filter(|par| par[0] == codigo)
        .map(|par| i32::from(par[1]))
        .sum();
    if bruto == 0 {
        return 0;
    }
    let refino = i32::from(item.refine.min(15));
    bruto * (refino + 10) / 10
}

fn somar_efeito(equip: &[ItemResumo; 16], codigo: u8) -> i32 {
    equip.iter().map(|item| valor_do_item(item, codigo)).sum()
}

fn dano_das_armas(equip: &[ItemResumo; 16]) -> i32 {
    let mut dano: i32 = equip
        .iter()
        .enumerate()
        .filter(|(slot, _)| *slot != 6 && *slot != 7)
        .map(|(_, item)| valor_do_item(item, EF_DAMAGE) + valor_do_item(item, EF_DAMAGE2))
        .sum();
    let esquerda = valor_do_item(&equip[6], EF_DAMAGE) + valor_do_item(&equip[6], EF_DAMAGE2);
    let direita = valor_do_item(&equip[7], EF_DAMAGE) + valor_do_item(&equip[7], EF_DAMAGE2);
    if equip[6].index != 0 && equip[7].index != 0 {
        dano += esquerda.max(direita);
    } else {
        dano += esquerda + direita;
    }
    dano
}

fn limitar(valor: i32, maximo: i16) -> i16 {
    i16::try_from(valor.clamp(i32::from(i16::MIN), i32::from(maximo))).unwrap_or(maximo)
}

/// Recalcula o score corrente, espelhando `BASE_GetCurrentScore`.
#[must_use]
pub fn recalcular(p: &PersonagemResumo) -> ScoreResumo {
    if !tem_base(p) {
        return p.current_score;
    }
    let Some((base_hp, base_mp, con_base, int_base, inc_hp, inc_mp)) = parametros(p.class) else {
        return p.base_score;
    };
    let mut s = p.base_score;
    s.level = p.level;
    s.hp = p.hp;
    s.mp = p.mp;

    s.ac = s.ac
        + somar_efeito(&p.equip, EF_AC)
        + somar_efeito(&p.equip, EF_ACADD)
        + somar_efeito(&p.equip, EF_ACADD2);
    s.damage += dano_das_armas(&p.equip);

    s.strength = limitar(
        i32::from(s.strength) + somar_efeito(&p.equip, EF_STR),
        i16::MAX,
    );
    s.intelligence = limitar(
        i32::from(s.intelligence) + somar_efeito(&p.equip, EF_INT),
        i16::MAX,
    );
    s.dexterity = limitar(
        i32::from(s.dexterity) + somar_efeito(&p.equip, EF_DEX),
        i16::MAX,
    );
    s.constitution = limitar(
        i32::from(s.constitution) + somar_efeito(&p.equip, EF_CON),
        i16::MAX,
    );

    let todos = somar_efeito(&p.equip, EF_SPECIALALL);
    let especiais = [
        i32::from(s.special[0]) + somar_efeito(&p.equip, EF_SPECIAL1),
        i32::from(s.special[1]) + somar_efeito(&p.equip, EF_SPECIAL2) + todos,
        i32::from(s.special[2]) + somar_efeito(&p.equip, EF_SPECIAL3) + todos,
        i32::from(s.special[3]) + somar_efeito(&p.equip, EF_SPECIAL4) + todos,
    ];
    s.special = [
        limitar(especiais[0], 200),
        limitar(especiais[1], 255),
        limitar(especiais[2], 255),
        limitar(especiais[3], 255),
    ];

    // `BASE_GetHpMp` usa os atributos-base (sem itens) para o HP/MP-base.
    let hp_base =
        (base_hp + (i32::from(p.base_score.constitution) - con_base) * 2 + p.level * inc_hp)
            .min(MAX_HP);
    let mp_base =
        (base_mp + (i32::from(p.base_score.intelligence) - int_base) * 2 + p.level * inc_mp)
            .min(MAX_MP);

    // Referência: o corrente recebe EF_HP/EF_MP, dobra com o delta de Con/Int dos
    // itens (`mhp = MaxHp + HPDelta`) e só então aplica HPADD/HPADD2 em porcentagem.
    let mut max_hp = hp_base + somar_efeito(&p.equip, EF_HP);
    let mut max_mp = mp_base + somar_efeito(&p.equip, EF_MP);
    let hp_delta = (i32::from(s.constitution) - i32::from(p.base_score.constitution)) * 2;
    let mp_delta = (i32::from(s.intelligence) - i32::from(p.base_score.intelligence)) * 2;
    max_hp = max_hp.saturating_add(max_hp.saturating_add(hp_delta));
    max_mp = max_mp.saturating_add(max_mp.saturating_add(mp_delta));

    let hp_add = 100 + somar_efeito(&p.equip, EF_HPADD) + somar_efeito(&p.equip, EF_HPADD2);
    let mp_add = 100 + somar_efeito(&p.equip, EF_MPADD) + somar_efeito(&p.equip, EF_MPADD2);
    s.max_hp = ((i64::from(max_hp) * i64::from(hp_add)) / 100).clamp(1, i64::from(MAX_HP)) as i32;
    s.max_mp = ((i64::from(max_mp) * i64::from(mp_add)) / 100).clamp(1, i64::from(MAX_MP)) as i32;
    s.hp = p.hp.min(s.max_hp);
    s.mp = p.mp.min(s.max_mp);
    s
}

/// Valores derivados de efeitos que ainda não têm campo em `ScoreResumo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Derivados {
    /// Ataque mágico corrente (`(EF_MAGIC + EF_MAGICADD + 1) / 4`).
    pub magic: i32,
    /// Crítico corrente (`EF_CRITICAL / 4`).
    pub critical: i32,
    /// Economia de mana (`EF_SAVEMANA`).
    pub save_mana: i32,
    /// Regeneração de HP por tick (`EF_REGENHP`).
    pub regen_hp: i32,
    /// Regeneração de MP por tick (`EF_REGENMP`).
    pub regen_mp: i32,
    /// Resistências por elemento (`EF_RESIST1..4` + `EF_RESISTALL`).
    pub resist: [i32; 4],
    /// Bônus de velocidade de ataque (`EF_ATTSPEED`).
    pub attack_speed: i32,
    /// Bônus de velocidade de corrida (`EF_RUNSPEED`).
    pub run_speed: i32,
}

/// Deriva os valores de efeitos usados por combate, magia e resistência.
#[must_use]
pub fn derivados(p: &PersonagemResumo) -> Derivados {
    let todos = somar_efeito(&p.equip, EF_RESISTALL);
    Derivados {
        magic: (somar_efeito(&p.equip, EF_MAGIC) + somar_efeito(&p.equip, EF_MAGICADD) + 1) / 4,
        critical: somar_efeito(&p.equip, EF_CRITICAL2).max(somar_efeito(&p.equip, EF_CRITICAL)) / 4,
        save_mana: somar_efeito(&p.equip, EF_SAVEMANA),
        regen_hp: somar_efeito(&p.equip, EF_REGENHP),
        regen_mp: somar_efeito(&p.equip, EF_REGENMP),
        resist: [
            somar_efeito(&p.equip, EF_RESIST1) + todos,
            somar_efeito(&p.equip, EF_RESIST2) + todos,
            somar_efeito(&p.equip, EF_RESIST3) + todos,
            somar_efeito(&p.equip, EF_RESIST4) + todos,
        ],
        attack_speed: somar_efeito(&p.equip, EF_ATTSPEED),
        run_speed: somar_efeito(&p.equip, EF_RUNSPEED),
    }
}

#[cfg(test)]
mod testes;
