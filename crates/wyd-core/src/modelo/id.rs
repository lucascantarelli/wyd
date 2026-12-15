//! Identificador estável de entidade (`C2`).

/// Identificador estável de entidade, atribuído em ordem crescente por [`crate::modelo::mundo::Mundo::spawn`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(u64);

impl EntityId {
    /// Valor numérico do identificador.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    pub(crate) const fn novo(valor: u64) -> Self {
        Self(valor)
    }
}
