//! Regra de morte por vida zero (`C2`).

/// `true` somente quando a vida chegou a zero.
#[must_use]
pub const fn sem_vida(vida: u32) -> bool {
    vida == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morte_so_em_vida_zero() {
        assert!(sem_vida(0));
        assert!(!sem_vida(1));
        assert!(!sem_vida(u32::MAX));
    }
}
