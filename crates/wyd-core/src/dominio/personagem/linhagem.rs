//! Vínculo de linhagem entre a 8ª e a 9ª skill (`C2`).

/// A 9ª skill só é aceita na linhagem guardada pela 8ª.
#[must_use]
pub const fn linhagem_compativel(linhagem_da_oitava: Option<u8>, linhagem: u8) -> bool {
    match linhagem_da_oitava {
        Some(escolhida) => escolhida == linhagem,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linhagem_so_combina_quando_guardada_igual() {
        assert!(linhagem_compativel(Some(0), 0));
        assert!(!linhagem_compativel(Some(1), 0));
        assert!(!linhagem_compativel(None, 0));
    }
}
