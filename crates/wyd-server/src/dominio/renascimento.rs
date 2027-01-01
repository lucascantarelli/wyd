//! Regras puras de morte e renascimento (`G-03`), portadas da referência OpenWYD.
//!
//! Fonte: `MobKilled.cpp` / `death_exp.go` / `pvpkilled.go` / `player_death.go` e
//! `_MSG_Restart.cpp` (`HP=2`). Os valores seguem a referência (`V` referência) e
//! ficam `H` no cliente 7662 até a captura; não há tabela de percentual nem chance
//! de drop (`PKDrop` desligado na referência). O respawn automático de 180 s é
//! regra de produto do dono (2026-12-28), não valor da referência nem do cliente
//! 7662: o build de referência só tem `Restart` C2S. O prazo é uma função pura sobre
//! segundos de um relógio injetável.
//!
//! O nível do banco é 1-based (`1` = nível 0 do legado); a conversão para o nível
//! legado 0-based acontece só nos limites da fórmula.

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_sim::dominio::progressao::ExpTable;

use super::basemob::PK_NEUTRAL;
use super::cidade::cidade_em;
mod chaos;
mod item_de_morte;
mod respawn;
pub use chaos::{calcular_chaos_pvp, cp_de_pk_point, AlteracaoDeChaos, CUR_KILL_MAX, TOT_KILL_MAX};
pub use item_de_morte::{
    aplicar_item_de_morte, mudanca_do_item_de_morte, mudanca_do_nyerds, ITEM_NYERDS,
    ITENS_DE_MORTE, SLOT_ITEM_DE_MORTE,
};
pub use respawn::{respawn_automatico_vencido, RESPAWN_AUTOMATICO_SEGUNDOS};

/// HP concedido ao renascer pela referência (`_MSG_Restart.cpp`; `H` no 7662).
pub const HP_AO_RENASCER: i32 = 2;
/// Menor `PKPoint` aceito por `SetPKPoint` (`GetFunc.cpp`; `0` = nunca persistido).
pub const PK_POINT_MIN: u8 = 1;
/// Maior `PKPoint` aceito por `SetPKPoint`.
pub const PK_POINT_MAX: u8 = 150;
/// Limites de `cp` no banco (`character_chaos.cp`): `PKPoint = cp + 75`.
pub const CP_MIN: i16 = -75;
/// Maior `cp` persistido; o cliente lê `cp + 75`.
pub const CP_MAX: i16 = 75;
/// `FREEEXP` do legado (`Server.cpp`): Mortal abaixo do nível 35 (0-based) não perde EXP.
/// No banco 1-based isso corresponde a `level <= 35`.
pub const FREEEXP_NIVEL: i32 = 35;

/// Formato da morte para a penalidade de EXP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDeMorte {
    /// Morte para monstro (`mobDeathExpLoss`).
    Monstro,
    /// Morte PvP no campo (`pvpExpLoss` + `pvpFieldExpLoss`).
    PvpCampo,
    /// Morte PvP em cidade/arena: sem perda de EXP (`_NN_In_Arena_No_Exp_Loss`).
    PvpArena,
}

impl TipoDeMorte {
    /// Classifica a morte pela origem e pela posição da vítima.
    ///
    /// Cidade (`CityLimit`) ou bloco `(1,31)` do mapa são a zona de arena da referência.
    #[must_use]
    pub fn de(posicao: Ponto, por_jogador: bool) -> Self {
        if !por_jogador {
            return Self::Monstro;
        }
        if zona_sem_perda_de_exp(posicao) {
            Self::PvpArena
        } else {
            Self::PvpCampo
        }
    }
}

/// `true` para posição em cidade ou no bloco `(1,31)` (arena de duelo) da referência.
#[must_use]
pub fn zona_sem_perda_de_exp(posicao: Ponto) -> bool {
    cidade_em(posicao).is_some() || (posicao.x / 128 == 1 && posicao.y / 128 == 31)
}

/// HP restaurado no respawn: [`HP_AO_RENASCER`] limitado ao HP máximo, com piso 1.
#[must_use]
pub fn hp_de_renascimento(hp_max: i32) -> i32 {
    HP_AO_RENASCER.min(hp_max).max(1)
}

/// Converte `character_chaos.cp` em `PKPoint` (`1..=150`); `cp + 75 = 0` no
/// legado significa "nunca persistido" e vira [`PK_NEUTRAL`].
#[must_use]
pub fn pk_point_de_cp(cp: i16) -> u8 {
    let ponto = i32::from(cp.clamp(CP_MIN, CP_MAX)) + i32::from(PK_NEUTRAL);
    if ponto < i32::from(PK_POINT_MIN) {
        PK_NEUTRAL
    } else {
        u8::try_from(ponto.min(i32::from(PK_POINT_MAX))).unwrap_or(PK_POINT_MAX)
    }
}

/// `true` quando o Mortal está protegido pelo `FREEEXP` (`level <= 35` no banco 1-based).
///
/// O modelo atual só tem Mortal (`ClassMaster`/Arch ficam fora desta fatia), então o
/// nível 1-based cobre o mesmo gate do legado.
#[must_use]
pub fn protegido_contra_perda_de_exp(nivel: i32) -> bool {
    nivel <= FREEEXP_NIVEL
}

/// Intervalo de EXP do nível (`NextLevelExpTier(level) - NextLevelExpTier(level-1)`
/// no legado); `None` fora da curva.
fn alpha_da_morte(curva: &impl ExpTable, nivel: i32) -> Option<i64> {
    let nivel = u16::try_from(nivel).ok()?;
    let atual = curva.exp_for_level(nivel)?;
    let proximo = curva.exp_for_level(nivel.checked_add(1)?)?;
    i64::try_from(proximo.saturating_sub(atual)).ok()
}

/// Divisor por faixa de nível legado (`0-based`), convertido para o banco `1-based`.
fn divisor_por_nivel(nivel: i32) -> i64 {
    match nivel {
        251.. => 100,
        201..=250 => 85,
        151..=200 => 70,
        101..=150 => 55,
        91..=100 => 50,
        81..=90 => 45,
        71..=80 => 40,
        61..=70 => 35,
        51..=60 => 30,
        41..=50 => 25,
        31..=40 => 22,
        _ => 20,
    }
}

/// Multiplicador de chaos da referência: `10 < PKPoint <= 25` usa `×3`; o resto `×5`.
fn multiplicador_de_chaos(pk_point: u8) -> i64 {
    if pk_point > 10 && pk_point <= 25 {
        3
    } else {
        5
    }
}

/// Perda de EXP por morte para monstro (`mobDeathExpLoss`).
///
/// Mortal com `level <= 35` perde `0`; o valor é limitado a `150_000`, multiplicado
/// por `3` ou `5` pelo `PKPoint` e limitado a `30_000`.
#[must_use]
pub fn perda_de_exp_pve(curva: &impl ExpTable, nivel: i32, pk_point: u8) -> i64 {
    if protegido_contra_perda_de_exp(nivel) {
        return 0;
    }
    let Some(alpha) = alpha_da_morte(curva, nivel) else {
        return 0;
    };
    let base = (alpha / divisor_por_nivel(nivel)).clamp(0, 150_000);
    (base * multiplicador_de_chaos(pk_point)).clamp(0, 30_000)
}

/// Perda de EXP por morte PvP no campo (`pvpExpLoss`).
///
/// O teto intermediário é `150_000` antes de `×3/×5` e `÷6`, com teto final de
/// `30_000`. O acréscimo de `SameClan`/`CurKill` e a recuperação de CP seguem fora
/// desta fatia; o chamador não tem esses dados no resumo.
#[must_use]
pub fn perda_de_exp_pvp(curva: &impl ExpTable, nivel: i32, pk_point: u8) -> i64 {
    if protegido_contra_perda_de_exp(nivel) {
        return 0;
    }
    let Some(alpha) = alpha_da_morte(curva, nivel) else {
        return 0;
    };
    let delta = (alpha / divisor_por_nivel(nivel)).clamp(0, 150_000);
    (delta * multiplicador_de_chaos(pk_point) / 6).clamp(0, 30_000)
}

/// Penalidade calculada para uma morte; o nível e a mochila não mudam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PenalidadeDeMorte {
    /// EXP antes da penalidade.
    pub exp_antes: i64,
    /// EXP depois da penalidade; nunca negativa.
    pub exp_depois: i64,
}

/// Aplica a fórmula da referência conforme o tipo da morte e o `cp` persistido.
///
/// O `cp` é lido de [`PersonagemResumo::cp`] (`character_chaos.cp`). A mochila
/// não é alterada: `PKDrop` está desligado no build de referência.
#[must_use]
pub fn penalidade_de_morte(
    curva: &impl ExpTable,
    personagem: &PersonagemResumo,
    tipo: TipoDeMorte,
) -> PenalidadeDeMorte {
    let exp_antes = personagem.exp.max(0);
    let pk_point = pk_point_de_cp(personagem.cp);
    let perdida = match tipo {
        TipoDeMorte::Monstro => perda_de_exp_pve(curva, personagem.level, pk_point),
        TipoDeMorte::PvpCampo => perda_de_exp_pvp(curva, personagem.level, pk_point),
        TipoDeMorte::PvpArena => 0,
    };
    PenalidadeDeMorte {
        exp_antes,
        exp_depois: (exp_antes - perdida).max(0),
    }
}

/// Monta o `SaveCharacterReward` da penalidade; `None` quando nada mudou.
///
/// `PKDrop` está desligado: a morte não tira item de `Carry`, então `items` sai
/// vazio. O item de morte 753/1726 ocupa `Equip[13]` e tem a carga (`EF_SANC`)
/// decrementada; ao zerar, o slot é limpo. A mudança vai em `equip` e é gravada
/// no mesmo `SaveCharacterReward` do respawn, mesmo sem perda de EXP. A EXP é
/// gravada preservando nível e moeda.
#[must_use]
pub fn save_de_penalidade(
    personagem: &PersonagemResumo,
    penalidade: &PenalidadeDeMorte,
) -> Option<CharacterRewardSave> {
    if personagem.exp < 0 {
        return None;
    }
    let equip = mudanca_do_item_de_morte(&personagem.equip);
    if penalidade.exp_depois == personagem.exp && equip.is_none() {
        return None;
    }
    Some(CharacterRewardSave {
        exp_expected: personagem.exp,
        exp_after: penalidade.exp_depois,
        level_expected: personagem.level,
        level_after: personagem.level,
        coin_expected: personagem.coin,
        coin_after: personagem.coin,
        items: Vec::new(),
        equip,
        chaos: None,
        bonus_de_nivel: None,
    })
}

#[cfg(test)]
mod testes;
