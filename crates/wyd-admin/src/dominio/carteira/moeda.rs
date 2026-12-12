//! moeda — regra pura do agregado, sem I/O.

use super::*;

/// Teto do saldo (`i32::MAX`), igual ao `CHECK` de `game.account_wallet`.
pub const MOEDA_MAX: i64 = 2_147_483_647;

/// Calcula o saldo resultante, recusando estouro e o intervalo do `CHECK`.
pub fn calcular_novo_saldo(atual: i64, delta: i64) -> Result<i64, ErroCarteira> {
    let novo = atual
        .checked_add(delta)
        .ok_or(ErroCarteira::RegraViolacao)?;
    if (0..=MOEDA_MAX).contains(&novo) {
        Ok(novo)
    } else {
        Err(ErroCarteira::RegraViolacao)
    }
}
