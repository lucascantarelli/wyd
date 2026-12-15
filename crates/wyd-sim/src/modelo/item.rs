//! Valor-base de drop por slot (`S2`).

/// Valor-base que a fórmula usa: o divisor do slot em `g_pDropRate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotDivisor(u32);

impl SlotDivisor {
    /// Divisor do slot; `0` e `1` são queda garantida, como no legado.
    #[must_use]
    pub const fn new(divisor: u32) -> Self {
        Self(divisor)
    }

    /// Divisor cru.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}
