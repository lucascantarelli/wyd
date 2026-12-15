//! Composição de acerto e dano em um round (`S2`).
//!
//! A regra de acerto vem de [`crate::dominio::acerto`] e a cadeia de dano de
//! [`crate::dominio::dano`]; este caso de uso aplica as duas na ordem documentada e
//! devolve o [`crate::modelo::rodada::Round`] com a vida restante.

use crate::dominio::acerto::hits;
use crate::dominio::dano::damage_chain;
use crate::modelo::atributos::Bps;
use crate::modelo::dano::DamageInput;
use crate::modelo::rodada::Round;

/// Resolve um golpe contra a vida atual do alvo.
#[must_use]
pub fn resolver_ataque(
    ataque: u32,
    defesa: u32,
    chance_acerto: Bps,
    roll: u32,
    vida: u32,
) -> Round {
    let acertou = hits(roll, chance_acerto);
    let dano = if acertou && vida > 0 {
        damage_chain(&DamageInput {
            base: ataque,
            defense: defesa,
            ..DamageInput::new(0)
        })
        .min(vida)
    } else {
        0
    };
    Round {
        acertou,
        dano,
        vida: vida.saturating_sub(dano),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ataque_compõe_acerto_e_dano_e_limita_a_vida() {
        let golpe = resolver_ataque(10, 0, Bps::from_percent(100), 0, 5);
        assert!(golpe.acertou);
        assert_eq!(golpe.dano, 5);
        assert_eq!(golpe.vida, 0);

        let erro = resolver_ataque(10, 0, Bps::ZERO, 0, 5);
        assert!(!erro.acertou);
        assert_eq!(erro.dano, 0);
        assert_eq!(erro.vida, 5);

        let sem_vida = resolver_ataque(10, 0, Bps::from_percent(100), 0, 0);
        assert!(sem_vida.acertou);
        assert_eq!(sem_vida.dano, 0);
        assert_eq!(sem_vida.vida, 0);
    }
}
