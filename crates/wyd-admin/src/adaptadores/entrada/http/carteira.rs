//! Rota de ajuste de carteira (`POST /accounts/{id}/wallet-adjustments`).

use crate::dominio::conta::identificador::IdConta;

/// Reconhece `/accounts/{id}/wallet-adjustments` e devolve a conta tipada.
pub(super) fn caminho_carteira(caminho: &str) -> Option<IdConta> {
    let resto = caminho.strip_prefix("/accounts/")?;
    let id = resto.strip_suffix("/wallet-adjustments")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    IdConta::novo(id.parse::<i64>().ok()?)
}
