//! Mobs de cena e recompensa ao matar (EXP, level-up, ouro e drops).
//!
//! A fonte é `NpcPronto::eh_mob_combatente`: definição de `content` com
//! `merchant == 0` e `STRUCT_MOB` do template com `Exp > 0` ou `Coin > 0`.
//! O estado de cena guarda HP/posição/score e o `Carry[64]` do template; as
//! fórmulas puras ficam no `wyd-sim` e a persistência atômica no core/DB.

use std::collections::HashMap;
use std::sync::{Arc, MutexGuard};

use wyd_core::dominio::combate::{AlvoDeGolpe, GeradorMsvc};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_sim::dominio::drop::SLOTS_DE_CARRY;
use wyd_sim::dominio::fadas;
use wyd_sim::dominio::progressao::aplicar_ganho_de_exp;
use wyd_sim::dominio::recompensa::{exp_do_abate, ouro_do_abate, ContextoDeAbate, TETO_DE_MOEDA};

use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::nivel;
use crate::dominio::npc::{ItemNpc, NpcPronto, ScoreNpc};
use crate::dominio::progressao::{curva_mortal, teto_exp_mortal};
use crate::infra::metricas_operacoes::MetricasDeOperacoes;
use wyd_core::modelo::posicao::Ponto;

mod drop;

pub(super) fn trancar_mobs(central: &super::CentralDeCena) -> MutexGuard<'_, MobsEmCena> {
    central
        .mobs
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl super::CentralDeCena {
    pub(crate) fn operacoes(&self) -> &MetricasDeOperacoes {
        &self.operacoes
    }

    pub(crate) fn catalogo(&self) -> Arc<CatalogoDeLoja> {
        Arc::clone(&self.catalogo)
    }
}

/// Criatura combatente em cena; não entra no mapa de sessões.
#[derive(Debug, Clone)]
pub(super) struct MobEmCena {
    pub(super) score: ScoreNpc,
    pub(super) posicao: Ponto,
    pub(super) hp: i32,
    pub(super) exp_reward: i64,
    pub(super) coin_reward: i64,
    pub(super) carry: [ItemNpc; SLOTS_DE_CARRY],
    pub(super) vivo: bool,
}

/// Estado dos mobs do mapa preparado; NPCs sem recompensa não entram.
#[derive(Default)]
pub(super) struct MobsEmCena {
    mapa: HashMap<u16, MobEmCena>,
}

impl MobsEmCena {
    pub(super) fn de_npcs(npcs: &[NpcPronto]) -> Self {
        let mut mapa = HashMap::new();
        for npc in npcs.iter().filter(|npc| npc.eh_mob_combatente()) {
            let hp = if npc.score.hp > 0 {
                npc.score.hp
            } else {
                npc.score.max_hp.max(1)
            };
            mapa.insert(
                npc.mob_id,
                MobEmCena {
                    score: npc.score,
                    posicao: npc.posicao,
                    hp,
                    exp_reward: npc.exp_reward,
                    coin_reward: npc.coin_reward,
                    carry: npc.carry,
                    vivo: true,
                },
            );
        }
        Self { mapa }
    }

    /// `true` para NPC comum ou mob ainda vivo; mob morto sai da vista.
    pub(super) fn visivel(&self, mob_id: u16) -> bool {
        self.mapa.get(&mob_id).is_none_or(|mob| mob.vivo)
    }

    pub(super) fn obter(&self, mob_id: u16) -> Option<&MobEmCena> {
        self.mapa.get(&mob_id)
    }

    pub(super) fn obter_mut(&mut self, mob_id: u16) -> Option<&mut MobEmCena> {
        self.mapa.get_mut(&mob_id)
    }

    pub(super) fn inserir(&mut self, mob_id: u16, mob: MobEmCena) {
        self.mapa.insert(mob_id, mob);
    }

    pub(super) fn contem(&self, mob_id: u16) -> bool {
        self.mapa.contains_key(&mob_id)
    }
}

/// Converte o score do mob no alvo da fórmula de golpe (`e_jogador = false`).
#[must_use]
pub(super) fn alvo_de_mob(mob: &MobEmCena) -> AlvoDeGolpe {
    AlvoDeGolpe {
        classe: 0,
        ac: mob.score.ac,
        destreza: i32::from(mob.score.dexterity),
        resistencias: [0; 4],
        e_jogador: false,
        cla_quatro: false,
        parry_add: 0,
        rsv: 0,
        refletir_dano: 0,
        refletir_pvp_pct: 0,
    }
}

/// Grau de item que soma `+2` ao `ExpBonus` (`CMob.cpp:837-838`).
const GRAU_DE_EXP: i16 = 7;
/// Gema Coral no modelo persistido (`gem_effect` 1–4 = Diamante, Esmeralda,
/// Coral, Garnet); no `CMob.cpp` é `itemGem == 2` (`BASE_GetItemGem` 0-based).
const GEMA_CORAL: u8 = 3;
/// Acréscimo de `ExpBonus` por item de grau 7 ou com gema Coral (`CMob.cpp:838,870`).
const EXP_BONUS_POR_ITEM: i64 = 2;

/// `ExpBonus` do matador: bônus de EXP da fada (`Equip[13]`) mais `+2` por item
/// de grau 7 e `+2` por item com gema Coral nos 16 slots de `Equip`.
fn exp_bonus(atacante: &PersonagemResumo, catalogo: &CatalogoDeLoja) -> i64 {
    let mut bonus = i64::from(fadas::bonus(atacante.equip[fadas::SLOT_FAMILIAR].index).exp);
    for item in &atacante.equip {
        if item.index <= 0 {
            continue;
        }
        if catalogo.grade(item.index) == Some(GRAU_DE_EXP) {
            bonus = bonus.saturating_add(EXP_BONUS_POR_ITEM);
        }
        if item.gem_effect == GEMA_CORAL {
            bonus = bonus.saturating_add(EXP_BONUS_POR_ITEM);
        }
    }
    bonus
}

pub(super) fn exp_base(
    atacante: &PersonagemResumo,
    mob: &MobEmCena,
    catalogo: &CatalogoDeLoja,
) -> i64 {
    let nivel_legado = atacante.level.max(1) - 1;
    exp_do_abate(
        mob.exp_reward,
        nivel_legado,
        mob.score.level,
        ContextoDeAbate {
            exp_bonus: exp_bonus(atacante, catalogo),
            ..ContextoDeAbate::default()
        },
    )
}

fn aplicar_exp_ganha(atacante: &mut PersonagemResumo, exp_ganho: i64) -> (i64, i32) {
    let ganho = u64::try_from(exp_ganho).unwrap_or(0);
    let tabela = curva_mortal();
    let teto = u64::try_from(teto_exp_mortal()).unwrap_or(0);
    let (nivel, total) = aplicar_ganho_de_exp(
        u16::try_from(atacante.level.max(1)).unwrap_or(1),
        u64::try_from(atacante.exp.max(0)).unwrap_or(0),
        ganho,
        &tabela,
        teto,
    );
    (i64::try_from(total).unwrap_or(i64::MAX), i32::from(nivel))
}

/// Aplica ao personagem uma EXP já calculada (solo ou cota da equipe) e rola
/// ouro/drops do abate; devolve o CAS a persistir.
///
/// Retorna `None` quando nada mudou ou o estado inicial está fora da faixa
/// aceita pelo core; o chamador não persiste nem responde `UpdateEtc`.
pub(super) fn conceder_com_exp(
    atacante: &mut PersonagemResumo,
    mob: &MobEmCena,
    exp_ganho: i64,
    rng: &mut GeradorMsvc,
    catalogo: &CatalogoDeLoja,
) -> Option<CharacterRewardSave> {
    let exp_expected = atacante.exp;
    let level_expected = atacante.level;
    let coin_expected = atacante.coin;
    if !(1..=400).contains(&level_expected) || exp_expected < 0 || coin_expected < 0 {
        return None;
    }
    let (exp_after, level_after) = aplicar_exp_ganha(atacante, exp_ganho);
    let ouro = ouro_do_abate(mob.coin_reward, mob.score.level, coin_expected, &mut || {
        rng.proximo()
    });
    let coin_after = coin_expected.saturating_add(ouro).min(TETO_DE_MOEDA);
    let itens = drop::sortear_itens(atacante, mob, rng, catalogo);
    if exp_after == exp_expected
        && level_after == level_expected
        && coin_after == coin_expected
        && itens.is_empty()
    {
        return None;
    }
    let plano_nivel = nivel::decidir_bonus_de_nivel(atacante, level_after);
    let bonus_de_nivel = plano_nivel.as_ref().map(|plano| plano.bonus);
    if let Some(plano) = plano_nivel {
        let mut depois = plano.depois;
        depois.exp = exp_after;
        depois.coin = coin_after;
        *atacante = depois;
    } else {
        atacante.exp = exp_after;
        atacante.level = level_after;
        atacante.current_score.level = level_after;
        atacante.base_score.level = level_after;
        atacante.coin = coin_after;
    }
    Some(CharacterRewardSave {
        exp_expected,
        exp_after,
        level_expected,
        level_after,
        coin_expected,
        coin_after,
        items: itens,
        equip: None,
        chaos: None,
        bonus_de_nivel,
    })
}

/// Combina recompensas de vários mobs abatidos no mesmo pacote em um único CAS.
pub(super) fn acumular(destino: &mut Option<CharacterRewardSave>, nova: CharacterRewardSave) {
    match destino {
        None => *destino = Some(nova),
        Some(acumulada) => {
            acumulada.exp_after = nova.exp_after;
            acumulada.level_after = nova.level_after;
            acumulada.coin_after = nova.coin_after;
            acumulada.items.extend(nova.items);
            if let Some(novo_bonus) = nova.bonus_de_nivel {
                match &mut acumulada.bonus_de_nivel {
                    Some(atual) => {
                        atual.score_bonus_after = novo_bonus.score_bonus_after;
                        atual.special_bonus_after = novo_bonus.special_bonus_after;
                        atual.skill_bonus_after = novo_bonus.skill_bonus_after;
                        atual.base_ac_after = novo_bonus.base_ac_after;
                        atual.current_ac_after = novo_bonus.current_ac_after;
                    }
                    None => acumulada.bonus_de_nivel = Some(novo_bonus),
                }
            }
        }
    }
}

#[cfg(test)]
mod testes;
