//! Ponto inteiro no plano da cena (`C2`).

/// Ponto inteiro no plano da cena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ponto {
    /// Coordenada horizontal.
    pub x: i32,
    /// Coordenada vertical.
    pub y: i32,
}

impl Ponto {
    /// Cria o ponto.
    pub fn novo(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}
