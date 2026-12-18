//! Leitura do DSN de sessão/personagem do ambiente.

use std::env;

use super::super::entrega::DSN_ENV;

/// DSN do papel `wyd_game` para sessão/personagem; vazia ou ausente desliga a persistência.
#[must_use]
pub fn url_do_ambiente() -> Option<String> {
    let url = env::var(DSN_ENV).ok()?;
    let url = url.trim();
    (!url.is_empty()).then(|| url.to_owned())
}
