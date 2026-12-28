//! Curva de EXP do Mortal (`g_pNextLevel` do 7662).
//!
//! O asset embutido guarda os 401 primeiros valores de `Basedef.cpp:625-695`:
//! os índices `0..=399` alimentam a [`ExpCurve`] (limiar cumulativo de cada
//! nível 1-based) e o índice `400` é o teto de EXP (`4_100_000_000`). Sem
//! banco, socket ou relógio.

use wyd_sim::dominio::progressao::ExpCurve;

const TEXTO_CURVA: &str = include_str!("../../assets/exp/g_pnextlevel.tsv");
const TETO_INDEX: usize = 400;

fn valores() -> Vec<u64> {
    TEXTO_CURVA
        .lines()
        .filter_map(|linha| linha.trim().parse::<u64>().ok())
        .collect()
}

/// Curva cumulativa dos níveis 1..=400 extraída do asset embutido.
///
/// # Panics
///
/// Nunca em operação normal: o asset versionado tem 401 valores monotônicos e
/// o teste unitário do módulo confere o formato na compilação.
#[must_use]
pub fn curva_mortal() -> ExpCurve {
    let todos = valores();
    let limiares = todos
        .get(..TETO_INDEX)
        .map(<[u64]>::to_vec)
        .unwrap_or_default();
    ExpCurve::new(limiares).expect("asset g_pnextlevel válido")
}

/// Curva com o limiar do nível 401 (teto) incluído, para a perda de EXP no nível 400.
///
/// Diferente de [`curva_mortal`], `exp_for_level(401)` devolve o teto de
/// `4_100_000_000`; a fórmula de morte usa o intervalo `nível+1 - nível`.
///
/// # Panics
///
/// Nunca em operação normal: o asset versionado tem 401 valores monotônicos.
#[must_use]
pub fn curva_de_morte() -> ExpCurve {
    ExpCurve::new(valores()).expect("asset g_pnextlevel válido para morte")
}

/// Teto de EXP do Mortal (`g_pNextLevel[MAX_LEVEL+1]`).
#[must_use]
pub fn teto_exp_mortal() -> i64 {
    valores()
        .get(TETO_INDEX)
        .and_then(|valor| i64::try_from(*valor).ok())
        .unwrap_or(4_100_000_000)
}

#[cfg(test)]
mod testes {
    use super::*;
    use wyd_sim::dominio::progressao::ExpTable;

    #[test]
    fn asset_tem_401_valores_monotonicos_e_marcos_do_legado() {
        let todos = valores();
        assert_eq!(todos.len(), 401);
        assert!(todos.windows(2).all(|par| par[1] >= par[0]));
        assert_eq!(todos[0], 0);
        assert_eq!(todos[49], 568_215);
        assert_eq!(todos[59], 1_068_035);
        assert_eq!(todos[119], 14_764_995);
        assert_eq!(todos[249], 164_046_770);
        assert_eq!(todos[399], 4_000_000_000);
        assert_eq!(todos[400], 4_100_000_000);
    }

    #[test]
    fn curva_cobre_niveis_1_a_400_e_teto_e_4100000000() {
        let curva = curva_mortal();
        assert_eq!(curva.max_level(), 400);
        assert_eq!(curva.exp_for_level(1), Some(0));
        assert_eq!(curva.exp_for_level(50), Some(568_215));
        assert_eq!(curva.exp_for_level(400), Some(4_000_000_000));
        assert_eq!(curva.exp_for_level(401), None);
        assert_eq!(teto_exp_mortal(), 4_100_000_000);
    }

    #[test]
    fn curva_de_morte_inclui_o_teto_do_nivel_401() {
        let curva = curva_de_morte();
        assert_eq!(curva.exp_for_level(400), Some(4_000_000_000));
        assert_eq!(curva.exp_for_level(401), Some(4_100_000_000));
        assert_eq!(curva.exp_for_level(402), None);
    }
}
