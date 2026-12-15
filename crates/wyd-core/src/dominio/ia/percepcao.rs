//! Percepção de um passo de IA (`C2`).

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
