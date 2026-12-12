//! Identificador de pessoa e de conta do portal.
//!
//! Regra pura: identificador válido é inteiro positivo. Zero ou negativo não
//! identifica linha em `portal.person` nem em `game.account`, então a ação
//! responde `422` antes de tocar no banco.

/// Verdadeiro quando `id` pode identificar uma linha existente.
#[must_use]
pub fn identificador_valido(id: i64) -> bool {
    id > 0
}

/// Conta do portal (`portal.person`) já validada como existente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdConta(i64);

impl IdConta {
    /// Aceita só inteiro positivo; o resto não identifica linha.
    #[must_use]
    pub fn novo(id: i64) -> Option<Self> {
        identificador_valido(id).then_some(Self(id))
    }

    /// Valor cru, para o pedido do banco.
    #[must_use]
    pub fn valor(self) -> i64 {
        self.0
    }
}

/// Personagem do jogo (`game.character`) já validado como existente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdPersonagem(i64);

impl IdPersonagem {
    /// Aceita só inteiro positivo; o resto não identifica linha.
    #[must_use]
    pub fn novo(id: i64) -> Option<Self> {
        identificador_valido(id).then_some(Self(id))
    }

    /// Valor cru, para o pedido do banco.
    #[must_use]
    pub fn valor(self) -> i64 {
        self.0
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn positivo_e_identificador_valido() {
        assert!(identificador_valido(1));
        assert!(identificador_valido(i64::MAX));
    }

    #[test]
    fn zero_e_negativo_nao_sao_identificador() {
        assert!(!identificador_valido(0));
        assert!(!identificador_valido(-1));
    }

    #[test]
    fn identificador_tipado_recusa_o_que_nao_existe() {
        assert_eq!(IdConta::novo(7).map(IdConta::valor), Some(7));
        assert_eq!(IdConta::novo(0), None);
        assert_eq!(IdPersonagem::novo(5).map(IdPersonagem::valor), Some(5));
        assert_eq!(IdPersonagem::novo(-5), None);
    }
}
