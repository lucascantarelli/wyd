//! Sinais e parada graciosa do processo (`WYDSRV-F1`).
//!
//! O sinal apenas publica `true` no `watch`; quem aceita conexões decide quando
//! parar de aceitar e drenar. Assim o teste usa o mesmo caminho do binário sem
//! enviar sinal ao sistema operacional.

use tokio::sync::watch;

/// Publica a parada quando `Ctrl+C` chegar.
pub async fn aguardar_ctrl_c(parar: watch::Sender<bool>) {
    if tokio::signal::ctrl_c().await.is_ok() {
        let _ = parar.send(true);
    }
}

/// Publica a parada imediatamente (usado por teste e por composição embutida).
pub fn parar_agora(parar: &watch::Sender<bool>) {
    let _ = parar.send(true);
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn parada_imediata_publica_no_watch() {
        let (parar, receptor) = watch::channel(false);
        parar_agora(&parar);
        assert!(*receptor.borrow());
    }
}
