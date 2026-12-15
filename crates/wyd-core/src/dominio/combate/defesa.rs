//! Durabilidade e desgaste de item (`C2`).

/// Modelo de durabilidade: cada uso consome `wear`, saturando em zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Durability {
    current: u32,
    max: u32,
}

impl Durability {
    /// Cria com `current` limitado a `max`; `max` zero é item sem durabilidade.
    pub fn new(current: u32, max: u32) -> Self {
        Self {
            current: current.min(max),
            max,
        }
    }

    /// Durabilidade restante.
    pub fn current(self) -> u32 {
        self.current
    }

    /// Aplica desgaste e devolve o restante.
    pub fn wear(self, amount: u32) -> Self {
        Self {
            current: self.current.saturating_sub(amount),
            max: self.max,
        }
    }

    /// `true` quando o item ainda pode ser usado.
    pub fn usable(self) -> bool {
        self.current > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durabilidade_satura_e_para_de_ser_usavel() {
        let item = Durability::new(5, 10).wear(3);
        assert_eq!(item.current(), 2);
        assert!(item.usable());
        assert!(!item.wear(9).usable());
        assert_eq!(Durability::new(99, 10).current(), 10);
    }
}
