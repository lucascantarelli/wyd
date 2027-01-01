//! Efeitos de fada no abate (slot Familiar `Equip[13]`): bônus de drop/EXP e
//! auto-agrupamento de drops no inventário.
//!
//! Percentuais: `planejamento-0.1.0/wyd/sistemas/fadas.md` §1 (guias oficiais).
//! Lista de itens auto-agrupados: `CMob.cpp::DetectFairyBuffer` (`g_pFairyAmounts`).
//! A Fada Prateada (`3914`) e a Dourada (`3915`) seguem a mesma lista do 7662;
//! auto-venda de não agrupáveis fica fora desta fórmula.

/// Slot Familiar no `STRUCT_MOB`.
pub const SLOT_FAMILIAR: usize = 13;

/// Teto por pilha de item agrupável (regra do jogo, `aglutinacao.md` §3).
pub const PILHA_MAXIMA: i32 = 120;

/// Itens que a fada junta automaticamente (`g_pFairyAmounts` do 7662).
pub const ITENS_AUTO_AGRUPADOS: [i16; 16] = [
    412, 413, 419, 420, 4019, 4020, 4024, 4025, 4026, 4027, 4028, 4117, 4118, 4119, 4120, 4121,
];

/// Bônus e capacidade de uma fada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BonusDeFada {
    /// Bônus percentual de drop (`DropBonus` do matador).
    pub drop: i32,
    /// Bônus percentual de EXP; entra como `ExpBonus` no abate.
    pub exp: i32,
    /// `true` para as fadas que auto-agrupam drops (3913, 3914 e 3915).
    pub auto_agrupa: bool,
}

/// Efeito da fada pelo índice em `Equip[13]`; índices desconhecidos são neutros.
#[must_use]
pub const fn bonus(index: i16) -> BonusDeFada {
    match index {
        3900 => BonusDeFada {
            drop: 0,
            exp: 16,
            auto_agrupa: false,
        },
        3901 => BonusDeFada {
            drop: 32,
            exp: 0,
            auto_agrupa: false,
        },
        3902 => BonusDeFada {
            drop: 32,
            exp: 16,
            auto_agrupa: false,
        },
        3903 => BonusDeFada {
            drop: 0,
            exp: 16,
            auto_agrupa: false,
        },
        3904 => BonusDeFada {
            drop: 32,
            exp: 0,
            auto_agrupa: false,
        },
        3905 => BonusDeFada {
            drop: 32,
            exp: 16,
            auto_agrupa: false,
        },
        3906 => BonusDeFada {
            drop: 0,
            exp: 16,
            auto_agrupa: false,
        },
        3907 => BonusDeFada {
            drop: 32,
            exp: 0,
            auto_agrupa: false,
        },
        3908 => BonusDeFada {
            drop: 32,
            exp: 16,
            auto_agrupa: false,
        },
        3911 | 3912 => BonusDeFada {
            drop: 0,
            exp: 16,
            auto_agrupa: false,
        },
        3913 => BonusDeFada {
            drop: 0,
            exp: 16,
            auto_agrupa: true,
        },
        3914 => BonusDeFada {
            drop: 32,
            exp: 16,
            auto_agrupa: true,
        },
        3915 => BonusDeFada {
            drop: 50,
            exp: 18,
            auto_agrupa: true,
        },
        _ => BonusDeFada {
            drop: 0,
            exp: 0,
            auto_agrupa: false,
        },
    }
}

/// `true` quando a fada em `Equip[13]` agrupa automaticamente o item dropado.
#[must_use]
pub fn auto_agrupa(index_fada: i16, item_index: i16) -> bool {
    bonus(index_fada).auto_agrupa && ITENS_AUTO_AGRUPADOS.contains(&item_index)
}

#[cfg(test)]
mod testes;
