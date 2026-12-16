//! Sistema de combate do tick (`C3`).
//!
//! A ordem do tick reserva o passo de combate entre movimento e habilidade. Nesta fatia
//! o mundo não tem alvo, ataque nem cooldown em andamento, então o sistema só registra o
//! passo; a regra entra na `C5` com o fluxo do fio, sem inventar dado aqui.

use super::{ContextoDoSistema, NomeDoSistema, ResultadoDoSistema};

/// Registra o passo de combate no tick.
pub fn executar(ctx: &mut ContextoDoSistema<'_>) -> ResultadoDoSistema {
    ctx.marcar_passo(NomeDoSistema::Combate);
    Ok(())
}
