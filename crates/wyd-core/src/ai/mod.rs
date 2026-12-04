//! IA de mob determinística (`WYDCORE-F3`).
//!
//! O mob não usa relógio nem aleatório: cada passo recebe a distância em tiles e se o
//! alvo está vivo. A política é a menor compatível com o combate por alcance de
//! Chebyshev: fora do alcance persegue; dentro, ataca; sem alvo, fica ocioso; vida zero
//! encerra. O dano em si continua no modelo de combate, não aqui.

/// Estado observável do mob.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoMob {
    /// Sem alvo.
    Ocioso,
    /// Alvo vivo fora do alcance.
    Perseguindo,
    /// Alvo dentro do alcance.
    Atacando,
    /// Vida zero.
    Morto,
}

/// Entrada de um passo de IA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percepcao {
    /// Vida atual do mob.
    pub vida: u32,
    /// Distância de Chebyshev até o alvo.
    pub distancia: u32,
    /// Alcance do ataque em tiles.
    pub alcance: u32,
    /// Alvo está vivo?
    pub alvo_vivo: bool,
}

/// Decide o próximo estado, sem efeito colateral.
#[must_use]
pub fn passo(estado: EstadoMob, percepcao: Percepcao) -> EstadoMob {
    if percepcao.vida == 0 || estado == EstadoMob::Morto {
        return EstadoMob::Morto;
    }
    if !percepcao.alvo_vivo {
        return EstadoMob::Ocioso;
    }
    if percepcao.distancia <= percepcao.alcance.max(1) {
        EstadoMob::Atacando
    } else {
        EstadoMob::Perseguindo
    }
}

/// Executa `passos` e devolve a trajetória, útil para replay e teste.
#[must_use]
pub fn trajetoria(inicial: EstadoMob, percepcoes: &[Percepcao]) -> Vec<EstadoMob> {
    let mut estado = inicial;
    percepcoes
        .iter()
        .map(|percepcao| {
            estado = passo(estado, *percepcao);
            estado
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn percepcao(distancia: u32, alvo_vivo: bool) -> Percepcao {
        Percepcao {
            vida: 10,
            distancia,
            alcance: 2,
            alvo_vivo,
        }
    }

    #[test]
    fn persegue_ate_o_alcance_e_depois_ataca() {
        assert_eq!(
            passo(EstadoMob::Ocioso, percepcao(5, true)),
            EstadoMob::Perseguindo
        );
        assert_eq!(
            passo(EstadoMob::Perseguindo, percepcao(2, true)),
            EstadoMob::Atacando
        );
    }

    #[test]
    fn sem_alvo_volta_a_ocioso_e_vida_zero_morre() {
        assert_eq!(
            passo(EstadoMob::Atacando, percepcao(1, false)),
            EstadoMob::Ocioso
        );
        assert_eq!(
            passo(
                EstadoMob::Atacando,
                Percepcao {
                    vida: 0,
                    ..percepcao(1, true)
                }
            ),
            EstadoMob::Morto
        );
    }

    #[test]
    fn trajetoria_e_deterministica() {
        let passos = [percepcao(8, true), percepcao(2, true), percepcao(1, false)];
        assert_eq!(
            trajetoria(EstadoMob::Ocioso, &passos),
            vec![
                EstadoMob::Perseguindo,
                EstadoMob::Atacando,
                EstadoMob::Ocioso
            ]
        );
    }
}
