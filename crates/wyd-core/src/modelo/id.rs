//! Identificadores estáveis (`C2`/contrato C4).
//!
//! Cada agregado tem seu próprio tipo de identificador para impedir troca acidental entre
//! sessão, conta, personagem e entidade do mundo.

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

/// Identificador de sessão de jogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(u64);

impl SessionId {
    /// Identificador a partir do valor numérico.
    #[must_use]
    pub const fn novo(valor: u64) -> Self {
        Self(valor)
    }

    /// Valor numérico do identificador.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Identificador de conta de jogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountId(u64);

impl AccountId {
    /// Identificador a partir do valor numérico.
    #[must_use]
    pub const fn novo(valor: u64) -> Self {
        Self(valor)
    }

    /// Valor numérico do identificador.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Identificador de personagem de jogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CharacterId(u64);

impl CharacterId {
    /// Identificador a partir do valor numérico.
    #[must_use]
    pub const fn novo(valor: u64) -> Self {
        Self(valor)
    }

    /// Valor numérico do identificador.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}
