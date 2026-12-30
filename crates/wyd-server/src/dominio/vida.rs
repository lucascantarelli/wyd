//! Regras puras de vida: regeneração natural, poções (`_MSG_UseItem`) e dano.
//!
//! Fonte: `ProcessSecMinTimer.cpp:760-799` (regeneração C++), `handler/mobai.go`
//! (`regenPlayers`, 10 ticks de 1 s, `ApplyHp`/`ApplyMp` até 2000 por segundo),
//! `handler/hpmp.go` (`setReqHp`/`applyHp`/`damageReqHp`), `_MSG_UseItem.cpp:101-148`
//! (`EF_VOLATILE`, `PotionDelay=100ms`) e `handler/item.go:1123-1164` (`useHealPotion`).
//! Valores das poções 400–409 recuperados do seed histórico
//! (`internal/migrations/seed_item_catalog.up.sql`); `content.item_catalog` não guarda
//! os campos `EF_HP`/`EF_MP`. `V` na referência; `H` no cliente 7662 até captura.

use wyd_core::modelo::personagem::ItemResumo;

/// Intervalo entre ticks de regeneração (1 s).
pub const INTERVALO_REGENERACAO_MS: u64 = 1000;
/// A cada 10 ticks (10 s) o alvo de pedido cresce `Level + 30`.
pub const TICKS_REGEN_NATURAL: u64 = 10;
/// Base somada ao nível legado (0-based) no crescimento de `ReqHp`/`ReqMp`.
pub const REGEN_NATURAL_BASE: i32 = 30;
/// Quanto `ApplyHp`/`ApplyMp` puxam do alvo de pedido por segundo.
pub const APPLY_CASTING: i32 = 2000;
/// Janela mínima entre usos de poção (`PotionDelay` no C++/Go).
pub const POTION_DELAY_MS: u64 = 100;

/// Recuperação de uma poção (`EF_HP`/`EF_MP`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EfeitoDePocao {
    /// HP somado a `ReqHp` (só com HP atual > 0).
    pub hp: i32,
    /// MP somada a `ReqMp`.
    pub mp: i32,
}

/// Valores das poções de HP (400–404) e MP (405–409).
#[must_use]
pub fn efeito_de_pocao(index: i16) -> Option<EfeitoDePocao> {
    let (hp, mp) = match index {
        400 => (50, 0),
        401 => (200, 0),
        402 => (300, 0),
        403 => (400, 0),
        404 => (500, 0),
        405 => (0, 50),
        406 => (0, 200),
        407 => (0, 300),
        408 => (0, 400),
        409 => (0, 500),
        _ => return None,
    };
    Some(EfeitoDePocao { hp, mp })
}

/// Incremento natural de `ReqHp`/`ReqMp` a cada 10 s para o nível do banco (1-based).
#[must_use]
pub fn incremento_natural(nivel_banco: i32) -> i32 {
    let nivel_legado = nivel_banco.saturating_sub(1).max(0);
    nivel_legado.saturating_add(REGEN_NATURAL_BASE).max(0)
}

/// Aplica uma poção aos alvos de pedido, sem alterar HP/MP atuais.
///
/// HP só entra com HP atual > 0 (`_MSG_UseItem.cpp`); MP entra sempre. Os alvos são
/// limitados ao máximo e têm piso no valor atual.
#[must_use]
pub fn aplicar_pocao(
    hp: i32,
    hp_max: i32,
    mp: i32,
    mp_max: i32,
    req_hp: i32,
    req_mp: i32,
    efeito: EfeitoDePocao,
) -> (i32, i32) {
    let req_hp = if hp > 0 && efeito.hp > 0 {
        req_hp.saturating_add(efeito.hp).clamp(hp, hp_max.max(hp))
    } else {
        req_hp.clamp(hp.max(0), hp_max.max(hp).max(0))
    };
    let req_mp = if efeito.mp > 0 {
        req_mp.saturating_add(efeito.mp).clamp(mp, mp_max.max(mp))
    } else {
        req_mp.clamp(mp.max(0), mp_max.max(mp).max(0))
    };
    (req_hp, req_mp)
}

/// Consome uma unidade do item: `None` quando a pilha zera e o slot deve ser limpo.
#[must_use]
pub fn consumir_unidade(item: ItemResumo) -> Option<ItemResumo> {
    if item.qty <= 1 {
        None
    } else {
        Some(ItemResumo {
            qty: item.qty - 1,
            ..item
        })
    }
}

/// Aplica dano ao HP e reduz o alvo `ReqHp` no mesmo valor, com piso no HP final.
#[must_use]
pub fn aplicar_dano_vida(hp: i32, req_hp: i32, dano: i32) -> (i32, i32) {
    let dano = dano.max(0);
    let novo_hp = hp.saturating_sub(dano).max(0);
    let novo_req = req_hp.saturating_sub(dano).max(novo_hp);
    (novo_hp, novo_req)
}

/// Um tick de regeneração: a cada 10º tick cresce o alvo em `incremento`; todo tick
/// puxa até [`APPLY_CASTING`] do alvo para HP/MP. Personagem morto (`HP <= 0`) não
/// regenera.
#[must_use]
pub fn aplicar_regeneracao(
    hp: i32,
    hp_max: i32,
    req_hp: i32,
    mp: i32,
    mp_max: i32,
    req_mp: i32,
    incremento: i32,
) -> (i32, i32, i32, i32) {
    if hp <= 0 {
        return (hp, mp, req_hp, req_mp);
    }
    let teto_hp = hp_max.max(hp);
    let teto_mp = mp_max.max(mp);
    let mut req_hp = req_hp.clamp(hp, teto_hp);
    let mut req_mp = req_mp.clamp(mp, teto_mp);
    let incremento = incremento.max(0);
    if incremento > 0 {
        if hp < hp_max {
            req_hp = req_hp.saturating_add(incremento).min(teto_hp);
        }
        if mp < mp_max {
            req_mp = req_mp.saturating_add(incremento).min(teto_mp);
        }
    }
    let hp = if hp < hp_max {
        hp.saturating_add(APPLY_CASTING).min(req_hp).min(hp_max)
    } else {
        hp
    };
    let mp = if mp < mp_max {
        mp.saturating_add(APPLY_CASTING).min(req_mp).min(mp_max)
    } else {
        mp
    };
    (hp, mp, req_hp, req_mp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pocao(index: i16) -> ItemResumo {
        ItemResumo {
            index,
            qty: 120,
            ..ItemResumo::VAZIO
        }
    }

    #[test]
    fn tabela_das_pocoes_400_a_409() {
        let esperado = [
            (400, 50, 0),
            (401, 200, 0),
            (402, 300, 0),
            (403, 400, 0),
            (404, 500, 0),
            (405, 0, 50),
            (406, 0, 200),
            (407, 0, 300),
            (408, 0, 400),
            (409, 0, 500),
        ];
        for (index, hp, mp) in esperado {
            assert_eq!(efeito_de_pocao(index), Some(EfeitoDePocao { hp, mp }));
        }
        assert_eq!(efeito_de_pocao(399), None);
        assert_eq!(efeito_de_pocao(410), None);
    }

    #[test]
    fn pocao_soma_no_alvo_respeita_morto_e_limita_ao_maximo() {
        let efeito = efeito_de_pocao(401).expect("poção 401");
        assert_eq!(aplicar_pocao(10, 100, 5, 50, 10, 5, efeito), (100, 5));
        assert_eq!(
            aplicar_pocao(0, 100, 5, 50, 0, 5, efeito),
            (0, 5),
            "morto não recupera"
        );
        assert_eq!(aplicar_pocao(10, 100, 5, 50, 90, 5, efeito), (100, 5));
        let efeito_mp = efeito_de_pocao(406).expect("poção 406");
        assert_eq!(aplicar_pocao(0, 100, 5, 50, 0, 5, efeito_mp), (0, 50));
        assert_eq!(aplicar_pocao(10, 100, 45, 50, 10, 45, efeito), (100, 45));
    }

    #[test]
    fn consumir_unidade_decrementa_ou_limpa() {
        assert_eq!(consumir_unidade(pocao(401)).map(|i| i.qty), Some(119));
        let ultima = ItemResumo {
            qty: 1,
            ..pocao(401)
        };
        assert_eq!(consumir_unidade(ultima), None);
    }

    #[test]
    fn dano_reduz_hp_e_alvo_com_piso() {
        assert_eq!(aplicar_dano_vida(100, 100, 30), (70, 70));
        assert_eq!(
            aplicar_dano_vida(100, 40, 30),
            (70, 70),
            "alvo acompanha o HP"
        );
        assert_eq!(aplicar_dano_vida(100, 100, 120), (0, 0));
    }

    #[test]
    fn regeneracao_natural_e_aplicacao_por_tick() {
        let incremento = incremento_natural(1);
        assert_eq!(incremento, 30);
        assert_eq!(incremento_natural(60), 89);
        let (hp, mp, req_hp, req_mp) = aplicar_regeneracao(10, 100, 10, 5, 50, 5, 0);
        assert_eq!(
            (hp, mp, req_hp, req_mp),
            (10, 5, 10, 5),
            "sem crescimento não puxa"
        );
        let (hp, mp, req_hp, req_mp) = aplicar_regeneracao(10, 100, 1000, 5, 50, 1000, 0);
        assert_eq!(
            (hp, req_hp),
            (100, 100),
            "alvo limitado ao máximo e ApplyHp sobe até ele"
        );
        assert_eq!(
            (mp, req_mp),
            (50, 50),
            "alvo limitado ao máximo e ApplyMp sobe até ele"
        );
        let (hp, mp, req_hp, req_mp) = aplicar_regeneracao(10, 100, 10, 5, 50, 5, incremento);
        assert_eq!(
            (hp, mp, req_hp, req_mp),
            (40, 35, 40, 35),
            "cresce o alvo e puxa no mesmo tick"
        );
        let (hp, mp, req_hp, req_mp) = aplicar_regeneracao(0, 100, 0, 5, 50, 5, incremento);
        assert_eq!(
            (hp, mp, req_hp, req_mp),
            (0, 5, 0, 5),
            "morto não regenera MP"
        );
    }
}
