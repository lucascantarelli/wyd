//! Regras puras da ponte dev-only de teleporte (`ReqTeleport`/`Action Effect=1`).
//!
//! A ponte reproduz apenas as duas rotas fixas da referência OpenWYD para a captura
//! `mapa-trocado`: Armia `(2116,2100)` ↔ Noatum `(1044,1724)`. O catálogo de mapas e as
//! rotas em conteúdo continuam fora desta fatia (`wyd-server/lacunas.md` §40).

use wyd_core::modelo::posicao::Ponto;

/// Máscara de porta usada pela referência (`x & 0xFFFC`, `y & 0xFFFC`).
const MASCARA_DE_PORTA: i32 = 0xFFFC;
const ARMIA_X: i32 = 2116;
const ARMIA_Y: i32 = 2100;
const NOATUM_X: i32 = 1044;
const NOATUM_Y: i32 = 1724;

/// Estado da ponte dev-only de teleporte no processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PonteDeTeleporte {
    /// Sem rotas dev-only: `ReqTeleport` não move o personagem.
    #[default]
    Desligada,
    /// Rotas dev-only fixas Armia ↔ Noatum (habilitada por `FEATURE_TELEPORTE_DEV`).
    DevOnly,
}

/// Resultado de uma operação de teleporte: origem e destino efetivos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Teleporte {
    /// Posição de origem antes do salto.
    pub origem: Ponto,
    /// Posição de destino aplicada.
    pub destino: Ponto,
}

/// Resolve o destino da ponte dev-only para a origem informada.
///
/// As duas rotas são recíprocas e comparam a coordenada com a máscara de 4 unidades da
/// referência (`x & 0xFFFC`, `y & 0xFFFC`); as demais origens não têm rota (`None`).
#[must_use]
pub fn destino_da_ponte_dev(origem: Ponto) -> Option<Ponto> {
    let x = origem.x & MASCARA_DE_PORTA;
    let y = origem.y & MASCARA_DE_PORTA;
    if (x, y) == (ARMIA_X, ARMIA_Y) {
        Some(Ponto::novo(NOATUM_X, NOATUM_Y))
    } else if (x, y) == (NOATUM_X, NOATUM_Y) {
        Some(Ponto::novo(ARMIA_X, ARMIA_Y))
    } else {
        None
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ponte_dev_tem_as_duas_rotas_reciprocas() {
        assert_eq!(
            destino_da_ponte_dev(Ponto::novo(2116, 2100)),
            Some(Ponto::novo(1044, 1724))
        );
        assert_eq!(
            destino_da_ponte_dev(Ponto::novo(1044, 1724)),
            Some(Ponto::novo(2116, 2100))
        );
    }

    #[test]
    fn ponte_dev_aceita_a_faixa_de_quatro_unidades_da_referencia() {
        assert_eq!(
            destino_da_ponte_dev(Ponto::novo(2119, 2103)),
            Some(Ponto::novo(1044, 1724))
        );
        assert_eq!(
            destino_da_ponte_dev(Ponto::novo(1047, 1727)),
            Some(Ponto::novo(2116, 2100))
        );
        assert_eq!(destino_da_ponte_dev(Ponto::novo(2112, 2100)), None);
        assert_eq!(destino_da_ponte_dev(Ponto::novo(0, 0)), None);
    }

    #[test]
    fn flag_da_ponte_e_explicita_e_desligada_por_padrao() {
        let flag = crate::dominio::canal::FEATURE_TELEPORTE_DEV;
        let flags = crate::dominio::canal::FeatureFlags::with_tokens(&[]);
        assert!(!flags.is_enabled(flag));
        let flags = crate::dominio::canal::FeatureFlags::with_tokens(&[flag]);
        assert!(flags.is_enabled(flag));
    }
}
