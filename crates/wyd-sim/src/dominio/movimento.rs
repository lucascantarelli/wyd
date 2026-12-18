//! Movimento — deslocamento puro por tick (`LSIM-09`, `S3`).
//!
//! Fonte: decisão do dono adotada em 2026-12-17 — expressão A do
//! `questionario-formulas-em-aberto.md` §3, registrada em `lacunas.md` §2/§6:
//! `delta = div_round(velocidade × ticks × terreno_bps, 10 000)`, uma única vez, inteiro, com
//! terreno neutro `10 000` (100%). O contrato vem do passo 6 do esqueleto
//! (`wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md` §2): entrada tipada e imutável,
//! saída tipada; o `sim` não lê mapa ou sessão.
//!
//! **O que este módulo não faz:** não resolve direção por eixo, não valida colisão, não consome
//! `ClientTick`, não lê relógio e não sorteia. O `wyd-core` aplica o delta e limita à cena.

use crate::dominio::aritmetica::div_round_u128;
use crate::modelo::atributos::Bps;

/// Versão desta fórmula (`LSIM-02`): muda quando o código altera o resultado.
pub const FORMULA_VERSION: u32 = 1;

/// Terreno neutro: `10 000` bps = 100% (`LSIM-09`).
pub const TERRENO_NEUTRO_BPS: Bps = Bps::FULL;

/// Escala de basis points (`10_000` = 100%).
pub const ESCALA_BPS: u128 = 10_000;

/// Delta de posição inteiro para `velocidade` durante `ticks` no terreno dado.
///
/// O produto é calculado em `u128`; o quociente é saturado em `u64::MAX` quando não cabe em
/// `u64` (`LSIM-04`). Entrada zero devolve zero.
#[must_use]
pub fn deslocamento(velocidade: u32, ticks: u32, terreno_bps: Bps) -> u64 {
    let produto = u128::from(velocidade)
        .saturating_mul(u128::from(ticks))
        .saturating_mul(u128::from(terreno_bps.raw()));
    let valor = div_round_u128(produto, ESCALA_BPS).unwrap_or_default();
    u64::try_from(valor).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terreno_neutro_e_velocidade_vezes_ticks() {
        assert_eq!(deslocamento(5, 2, TERRENO_NEUTRO_BPS), 10);
    }

    #[test]
    fn terreno_reduz_o_passo_em_bps() {
        assert_eq!(deslocamento(4, 3, Bps::new(15_000)), 18);
        assert_eq!(deslocamento(5, 2, Bps::new(5_000)), 5);
    }

    #[test]
    fn arredonda_meio_para_longe_do_zero_uma_vez() {
        assert_eq!(deslocamento(1, 1, Bps::new(5_000)), 1);
        assert_eq!(deslocamento(1, 1, Bps::new(4_999)), 0);
    }

    #[test]
    fn zero_devolve_zero_e_overflow_satura() {
        assert_eq!(deslocamento(0, 10, TERRENO_NEUTRO_BPS), 0);
        assert_eq!(deslocamento(10, 0, TERRENO_NEUTRO_BPS), 0);
        assert_eq!(deslocamento(10, 1, Bps::ZERO), 0);
        assert_eq!(
            deslocamento(u32::MAX, u32::MAX, Bps::new(u32::MAX)),
            u64::MAX
        );
    }
}
