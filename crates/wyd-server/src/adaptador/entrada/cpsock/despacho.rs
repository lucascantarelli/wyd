//! Limite de espera do despacho de chat e broadcast para vários destinos.
//!
//! O prazo ocioso do perfil (120 s) é longo demais para segurar a thread de uma
//! sessão ou do consumidor de controle a cada destino. O despacho usa um teto
//! total de 1 s dividido igualmente entre os destinos; o escritor encerra o
//! socket do destino que não aceitar o quadro dentro da sua parte.

use std::time::Duration;

/// Teto total de espera de um despacho para todos os destinos.
pub(super) const PRAZO_DESPACHO: Duration = Duration::from_secs(1);

/// Parte do teto total que cabe a cada destino do despacho.
///
/// A soma das partes não passa de [`PRAZO_DESPACHO`]; destino que estoura a sua
/// parte tem a escrita abortada e o socket encerrado pelo escritor.
pub(super) fn limite_por_destino(destinos: usize) -> Duration {
    if destinos == 0 {
        return PRAZO_DESPACHO;
    }
    let quantidade = u32::try_from(destinos).unwrap_or(u32::MAX);
    PRAZO_DESPACHO / quantidade
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn parte_por_destino_soma_dentro_do_teto() {
        assert_eq!(limite_por_destino(0), PRAZO_DESPACHO);
        assert_eq!(limite_por_destino(1), PRAZO_DESPACHO);
        assert_eq!(limite_por_destino(2), Duration::from_millis(500));
        assert_eq!(limite_por_destino(10), Duration::from_millis(100));
        let soma = limite_por_destino(3) * 3;
        assert!(soma <= PRAZO_DESPACHO);
    }
}
