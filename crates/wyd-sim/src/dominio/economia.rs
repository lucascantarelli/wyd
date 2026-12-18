//! Economia — repasse de imposto ao dono do castelo (`LSIM-08`, `S3`).
//!
//! Fonte: decisão do dono de 2026-12-14 (`checklist-aceite-donos.md` §7.2.4;
//! `questionario-formulas-em-aberto.md` §2). A única regra confirmada na referência do jogo é o
//! repasse de **40%** do imposto arrecadado ao dono do castelo; o rateio por cidade e o preço de
//! loja de NPC ficam fora. A expressão é
//! `repasse = div_round(imposto_bruto × share_bps, 10 000)`, com `share_bps` vindo do conteúdo
//! (`4 000` é o primeiro valor provado, provisório e a calibrar) e uma única aplicação de
//! arredondamento meio-para-longe-do-zero (`LSIM-04`).
//!
//! **O que este módulo não faz:** não calcula o imposto bruto (quem arrecada o entrega pronto),
//! não rateia por cidade e não formata a exibição.

use crate::dominio::aritmetica::div_round_u128;
use crate::modelo::atributos::Bps;
use crate::modelo::dinheiro::Dinheiro;

/// Versão desta fórmula (`LSIM-02`): muda quando o código altera o resultado.
pub const FORMULA_VERSION: u32 = 1;

/// Primeiro valor provado na referência: 40% de repasse (`LSIM-08`), sujeito a calibração.
pub const SHARE_PADRAO_BPS: Bps = Bps::new(4_000);

/// Escala de basis points (`10_000` = 100%).
pub const ESCALA_BPS: u128 = 10_000;

/// Repasse ao dono do castelo, em unidades menores inteiras.
///
/// `produto` é calculado em `u128` para não estourar antes do arredondamento; o resultado é
/// saturado em `u64::MAX` quando o quociente não cabe em `u64` (`LSIM-04`).
#[must_use]
pub fn repasse(imposto_bruto: Dinheiro, share_bps: Bps) -> Dinheiro {
    let produto = u128::from(imposto_bruto.unidades()).saturating_mul(u128::from(share_bps.raw()));
    let valor = div_round_u128(produto, ESCALA_BPS).unwrap_or_default();
    Dinheiro::new(u64::try_from(valor).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarenta_por_cento_do_imposto() {
        assert_eq!(
            repasse(Dinheiro::new(1_000), SHARE_PADRAO_BPS),
            Dinheiro::new(400)
        );
    }

    #[test]
    fn zero_e_cem_por_cento_sao_neutros() {
        assert_eq!(repasse(Dinheiro::ZERO, SHARE_PADRAO_BPS), Dinheiro::ZERO);
        assert_eq!(repasse(Dinheiro::new(123), Bps::ZERO), Dinheiro::ZERO);
        assert_eq!(repasse(Dinheiro::new(123), Bps::FULL), Dinheiro::new(123));
    }

    #[test]
    fn arredonda_meio_para_longe_do_zero_uma_vez() {
        // 1 × 5 000 / 10 000 = 0,5 → 1.
        assert_eq!(repasse(Dinheiro::new(1), Bps::new(5_000)), Dinheiro::new(1));
        // 1 × 4 999 / 10 000 = 0,4999 → 0.
        assert_eq!(repasse(Dinheiro::new(1), Bps::new(4_999)), Dinheiro::ZERO);
    }

    #[test]
    fn overflow_satura_em_u64_max() {
        assert_eq!(
            repasse(Dinheiro::new(u64::MAX), Bps::FULL),
            Dinheiro::new(u64::MAX)
        );
        assert_eq!(
            repasse(Dinheiro::new(u64::MAX), Bps::new(u32::MAX)),
            Dinheiro::new(u64::MAX)
        );
    }
}
