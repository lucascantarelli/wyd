//! Sondas `/health` e `/ready`.

use super::resposta::{resposta_health, Resposta};

pub(super) fn resposta_saude(metodo: &str, caminho: &str, pronto: bool) -> Option<Resposta> {
    if metodo != "GET" {
        return None;
    }
    match caminho {
        "/health" => Some(resposta_health()),
        "/ready" if pronto => Some(Resposta::nova(200, "{\"pronto\":true}")),
        "/ready" => Some(Resposta::nova(503, "{\"erro\":\"ADM_DB_UNAVAILABLE\"}")),
        _ => None,
    }
}
