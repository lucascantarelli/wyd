//! Sistema de entrada do tick (`C3`/`C4`).
//!
//! Consome um valor do [`crate::modelo::sorteio::Sorteio`] e lê o instante pela porta de
//! relógio injetada: nenhuma regra de jogo usa o valor sorteado nesta fatia, mas o fluxo
//! é avançado no início do tick para manter a sequência determinística.

use super::{ContextoDoSistema, NomeDoSistema, ResultadoDoSistema};

/// Registra o passo, consome o valor do sorteio e lê o relógio do tick.
pub fn executar(ctx: &mut ContextoDoSistema<'_>) -> ResultadoDoSistema {
    ctx.marcar_passo(NomeDoSistema::Entrada);
    let _sorteado = ctx.sortear();
    ctx.ler_relogio();
    Ok(())
}
