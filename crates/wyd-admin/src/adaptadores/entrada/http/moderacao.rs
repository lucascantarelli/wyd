//! Rota de moderação da conta (`POST /accounts/{id}/moderation`).

use crate::dominio::conta::identificador::IdConta;

/// Reconhece `/accounts/{id}/moderation` e devolve a conta tipada.
pub(super) fn caminho_moderacao(caminho: &str) -> Option<IdConta> {
    let resto = caminho.strip_prefix("/accounts/")?;
    let id = resto.strip_suffix("/moderation")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    IdConta::novo(id.parse::<i64>().ok()?)
}
