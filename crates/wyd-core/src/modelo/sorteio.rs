//! Gerador determinístico de valores do tick (`C3`).
//!
//! O `wyd-sim` é dono de fórmula pura e não recebe RNG (`LCORE-03`); o `core` consome
//! o sorteio. O estado interno faz parte do resumo da simulação.

/// Gerador determinístico (xorshift64*), sem dependência externa.
///
/// Semente zero é substituída por uma constante: xorshift com estado zero não sai de zero.
/// A semente e a sequência são as mesmas em qualquer plataforma.
#[derive(Debug, Clone)]
pub struct Sorteio {
    estado: u64,
}

impl Sorteio {
    /// Cria o gerador a partir da semente da simulação.
    pub fn novo(semente: u64) -> Self {
        Self {
            estado: if semente == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                semente
            },
        }
    }

    /// Próximo valor da sequência.
    pub fn proximo(&mut self) -> u64 {
        let mut x = self.estado;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.estado = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Estado interno, parte do resumo da simulação.
    pub fn estado(&self) -> u64 {
        self.estado
    }
}
