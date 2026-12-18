//! Execução determinística de um cenário (`S4`).
//!
//! Cada round gera um roll de acerto e chama [`crate::aplicacao::resolver_ataque`]; nenhuma
//! fórmula é recalculada aqui. O relatório é montado em [`super::relatorio`].

use crate::aplicacao::resolver_ataque::resolver_ataque;
use crate::cenario::entrada::Cenario;
use crate::cenario::relatorio::Relatorio;

/// Executa o cenário.
#[must_use]
pub fn executar(cenario: &Cenario) -> Relatorio {
    let mut estado = if cenario.seed == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        cenario.seed
    };
    let mut vida = cenario.vida;
    let mut rounds = Vec::with_capacity(cenario.rounds as usize);
    for _ in 0..cenario.rounds {
        estado = proximo(estado);
        let roll = u32::try_from(estado % 10_000).unwrap_or(0);
        let round = resolver_ataque(
            cenario.ataque,
            cenario.defesa,
            cenario.chance_acerto,
            roll,
            vida,
        );
        vida = round.vida;
        rounds.push(round);
    }
    Relatorio::montar(cenario, rounds)
}

fn proximo(mut x: u64) -> u64 {
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesmo_seed_produz_mesmo_texto_e_hash() {
        let a = executar(&Cenario::referencia());
        let b = executar(&Cenario::referencia());
        assert_eq!(a.texto, b.texto);
        assert_eq!(a.hash, b.hash);
        assert_eq!(a.rounds, b.rounds);
    }

    #[test]
    fn seed_diferente_muda_o_relatorio() {
        let a = executar(&Cenario::referencia());
        let b = executar(&Cenario {
            seed: 43,
            ..Cenario::referencia()
        });
        assert_ne!(a.hash, b.hash);
    }
}
