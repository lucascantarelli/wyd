//! Velocidade de passo derivada do `attack_run` do personagem.
//!
//! Reproduz `BASE_GetSpeed` (`Basedef.cpp:1250-1262`): o nibble baixo de `AttackRun`
//! limitado a 1..6. O cliente não escolhe a velocidade do passo; o valor autoritativo
//! vem do personagem carregado no login/seleção.

/// Menor passo permitido para um personagem em movimento.
const VELOCIDADE_MINIMA: u8 = 1;
/// Maior passo permitido pela referência (`BASE_GetSpeed`).
const VELOCIDADE_MAXIMA: u8 = 6;
/// Passo com montaria equipada: a referência Go (`item.go:2560-2586`) usa os
/// degraus 2 sem bônus, 4 com botas e 6 com montaria, sempre limitado a 6.
pub const VELOCIDADE_MONTADO: u8 = 6;

/// Aplica o degrau de montaria ao byte `attack_run` sem alterar o nibble alto.
#[must_use]
pub const fn attack_run_com_montaria(attack_run: u8, montado: bool) -> u8 {
    if montado {
        (attack_run & 0xF0) | VELOCIDADE_MONTADO
    } else {
        attack_run
    }
}

/// Velocidade autoritativa de um personagem a partir do byte `attack_run`.
///
/// O nibble baixo é a velocidade de movimento normal; os valores fora de 1..=6 são
/// limitados como em `BASE_GetSpeed`. Sem score (`attack_run = 0`) o passo é 1.
#[must_use]
pub fn velocidade_base(attack_run: u8) -> u8 {
    (attack_run & 0x0F).clamp(VELOCIDADE_MINIMA, VELOCIDADE_MAXIMA)
}

/// Compara o `speed` recebido do cliente com a velocidade autoritativa.
///
/// Devolve `(velocidade_efetiva, divergente)`. A velocidade efetiva é sempre a do
/// personagem; `divergente` indica que o cliente pediu outro valor e a borda deve
/// registrar o ajuste. O cliente pode enviar qualquer `i32`, inclusive negativo.
#[must_use]
pub fn velocidade_efetiva(solicitada: i32, attack_run: u8) -> (u8, bool) {
    let efetiva = velocidade_base(attack_run);
    (efetiva, solicitada != i32::from(efetiva))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn base_segue_nibble_baixo_com_clamp_de_um_a_seis() {
        assert_eq!(velocidade_base(0), 1, "sem score vira passo mínimo");
        assert_eq!(velocidade_base(1), 1);
        assert_eq!(velocidade_base(2), 2);
        assert_eq!(velocidade_base(0x52), 2, "seed 82 tem nibble baixo 2");
        assert_eq!(velocidade_base(6), 6);
        assert_eq!(velocidade_base(7), 6, "nibble 7 é limitado a 6");
        assert_eq!(velocidade_base(0x5F), 6);
        assert_eq!(velocidade_base(0x10), 1, "nibble baixo 0 vira 1");
        assert_eq!(velocidade_base(u8::MAX), 6);
    }

    #[test]
    fn montaria_sobe_o_passo_para_seis() {
        assert_eq!(attack_run_com_montaria(0x52, false), 0x52);
        assert_eq!(attack_run_com_montaria(0x52, true), 0x56);
        assert_eq!(velocidade_base(attack_run_com_montaria(0x52, true)), 6);
        assert_eq!(attack_run_com_montaria(0x10, true), 0x16);
    }

    #[test]
    fn efetiva_usa_autoridade_e_sinaliza_divergencia() {
        assert_eq!(velocidade_efetiva(2, 0x52), (2, false));
        assert_eq!(
            velocidade_efetiva(4, 0x52),
            (2, true),
            "speed 4 com attack_run 82 é reduzido para 2"
        );
        assert_eq!(
            velocidade_efetiva(2, 0x56),
            (6, true),
            "speed menor que a autoridade não reduz o passo do servidor"
        );
        assert_eq!(velocidade_efetiva(-1, 0x52), (2, true));
        assert_eq!(velocidade_efetiva(i32::MIN, 0x52), (2, true));
        assert_eq!(velocidade_efetiva(i32::MAX, 0x52), (2, true));
        assert_eq!(velocidade_efetiva(1, 0), (1, false));
        assert_eq!(velocidade_efetiva(6, 7), (6, false));
    }
}
