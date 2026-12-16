//! Sistema de habilidade do tick (`C3`).
//!
//! A ordem do tick reserva o passo de habilidade depois do combate. Nesta fatia o mundo
//! não tem personagem com habilidade em uso, então o sistema só registra o passo; a
//! regra entra na `C5`, sem inventar catálogo ou efeito aqui.

use super::{ContextoDoSistema, NomeDoSistema, ResultadoDoSistema};

/// Registra o passo de habilidade no tick.
pub fn executar(ctx: &mut ContextoDoSistema<'_>) -> ResultadoDoSistema {
    ctx.marcar_passo(NomeDoSistema::Habilidade);
    Ok(())
}
