//! Recuo exponencial do laço de aceite do CPSock.

use std::time::Duration;

const ESPERA_ACEITE_INICIAL: Duration = Duration::from_millis(50);
const ESPERA_ACEITE_MAXIMA: Duration = Duration::from_secs(1);

pub(super) struct RecuoDeAceite {
    proxima: Duration,
    falhas: u32,
}

impl RecuoDeAceite {
    pub(super) fn novo() -> Self {
        Self {
            proxima: ESPERA_ACEITE_INICIAL,
            falhas: 0,
        }
    }

    pub(super) fn falhar(&mut self) -> (u32, Duration) {
        self.falhas = self.falhas.saturating_add(1);
        let espera = self.proxima;
        self.proxima = self.proxima.saturating_mul(2).min(ESPERA_ACEITE_MAXIMA);
        (self.falhas, espera)
    }

    pub(super) fn recuperar(&mut self) -> u32 {
        let falhas = self.falhas;
        self.falhas = 0;
        self.proxima = ESPERA_ACEITE_INICIAL;
        falhas
    }
}
