//! Chaos da morte PvP (`pvpkilled.go`): transferência de CP, recuperação da
//! vítima e streaks `CurKill`/`TotKill`.

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::recompensa::ChaosSave;

use super::{pk_point_de_cp, TipoDeMorte, CP_MAX, CP_MIN, PK_NEUTRAL, PK_POINT_MAX, PK_POINT_MIN};

/// Limite de `CurKill` na referência (`pvpkilled.go`).
pub const CUR_KILL_MAX: u8 = 200;
/// Limite de `TotKill` na referência (`pvpkilled.go`).
pub const TOT_KILL_MAX: u16 = 32_767;

/// Converte `PKPoint` (`1..=150`) em `character_chaos.cp`: `cp = PKPoint - 75`.
///
/// Limites seguem `SetPKPoint`/`clampPKPoint` da referência; o valor `0` nunca é
/// produzido como `cp` novo (`PKPoint` mínimo 1 vira `-74`).
#[must_use]
pub fn cp_de_pk_point(pk_point: u8) -> i16 {
    let ponto = pk_point.clamp(PK_POINT_MIN, PK_POINT_MAX);
    i16::from(ponto) - i16::from(PK_NEUTRAL)
}

/// Mudança de `cp`/`CurKill`/`TotKill` de um personagem numa morte PvP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlteracaoDeChaos {
    /// `cp` antes da morte (`-75..=75`).
    pub cp_antes: i16,
    /// `cp` depois da morte (`-75..=75`).
    pub cp_depois: i16,
    /// `CurKill` antes da morte.
    pub cur_kill_antes: u8,
    /// `CurKill` depois da morte.
    pub cur_kill_depois: u8,
    /// `TotKill` antes da morte.
    pub tot_kill_antes: u16,
    /// `TotKill` depois da morte.
    pub tot_kill_depois: u16,
}

impl AlteracaoDeChaos {
    /// `true` quando algum campo muda.
    #[must_use]
    pub fn mudou(&self) -> bool {
        self.cp_depois != self.cp_antes
            || self.cur_kill_depois != self.cur_kill_antes
            || self.tot_kill_depois != self.tot_kill_antes
    }

    /// Converte a alteração no CAS persistido por `SaveCharacterReward`.
    #[must_use]
    pub fn como_save(&self) -> ChaosSave {
        ChaosSave {
            cp_expected: self.cp_antes,
            cp_after: self.cp_depois,
            cur_kill_expected: self.cur_kill_antes,
            cur_kill_after: self.cur_kill_depois,
            tot_kill_expected: self.tot_kill_antes,
            tot_kill_after: self.tot_kill_depois,
        }
    }
}

/// Chaos da morte PvP conforme `pvpkilled.go`.
///
/// Devolve `(assassino, vítima)` para `PvpCampo`/`PvpArena`; `None` para morte
/// PvE. Sem os dados de clã/guerra/capa no resumo, vale o ramo padrão da
/// referência (`SameClan=false`, `Guilty=false`, `atWar=false`, sem capa):
/// no campo o assassino perde `clamp(3*PKPoint/ -25, -9, 0)` de CP e a vítima
/// recupera `1` de `PKPoint` se ainda estiver abaixo de 75; na cidade/arena o
/// assassino perde `clamp(3*PKPoint/ -20, -9, 0)` e a vítima não recupera.
/// Em ambos os casos o assassino ganha `CurKill` (até 200) e `TotKill` (até
/// 32767), e o `CurKill` da vítima zera.
#[must_use]
pub fn calcular_chaos_pvp(
    assassino: &PersonagemResumo,
    vitima: &PersonagemResumo,
    tipo: TipoDeMorte,
) -> Option<(AlteracaoDeChaos, AlteracaoDeChaos)> {
    if !matches!(tipo, TipoDeMorte::PvpCampo | TipoDeMorte::PvpArena) {
        return None;
    }
    let pk_vitima = i32::from(pk_point_de_cp(vitima.cp));
    let divisor = if tipo == TipoDeMorte::PvpArena {
        -20
    } else {
        -25
    };
    let perdido = (3 * pk_vitima / divisor).clamp(-9, 0) as i16;
    let pk_assassino = i32::from(pk_point_de_cp(assassino.cp));
    let pk_assassino_depois = (pk_assassino + i32::from(perdido)).clamp(1, 150) as u8;
    let cp_assassino_depois = cp_de_pk_point(pk_assassino_depois);
    let cur_assassino_depois = if assassino.cur_kill < CUR_KILL_MAX {
        assassino.cur_kill + 1
    } else {
        assassino.cur_kill
    };
    let tot_assassino_depois = if assassino.tot_kill < TOT_KILL_MAX {
        assassino.tot_kill + 1
    } else {
        assassino.tot_kill
    };
    let cp_vitima_depois = if tipo == TipoDeMorte::PvpCampo && pk_vitima < i32::from(PK_NEUTRAL) {
        (vitima.cp + 1).clamp(CP_MIN, CP_MAX)
    } else {
        vitima.cp
    };
    let assassino = AlteracaoDeChaos {
        cp_antes: assassino.cp,
        cp_depois: cp_assassino_depois,
        cur_kill_antes: assassino.cur_kill,
        cur_kill_depois: cur_assassino_depois,
        tot_kill_antes: assassino.tot_kill,
        tot_kill_depois: tot_assassino_depois,
    };
    let vitima = AlteracaoDeChaos {
        cp_antes: vitima.cp,
        cp_depois: cp_vitima_depois,
        cur_kill_antes: vitima.cur_kill,
        cur_kill_depois: 0,
        tot_kill_antes: vitima.tot_kill,
        tot_kill_depois: vitima.tot_kill,
    };
    Some((assassino, vitima))
}
