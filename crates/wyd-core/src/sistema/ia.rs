//! Sistema de IA do tick (`C3`).
//!
//! A ordem do tick reserva o passo de IA depois da habilidade. Nesta fatia o mundo não
//! guarda estado de mob nem percepção, então o sistema só registra o passo; a política
//! pura já existe em `dominio/ia` e entra no tick na `C5`, sem inventar estado aqui.

use super::{ContextoDoSistema, NomeDoSistema, ResultadoDoSistema};

/// Registra o passo de IA no tick.
pub fn executar(ctx: &mut ContextoDoSistema<'_>) -> ResultadoDoSistema {
    ctx.marcar_passo(NomeDoSistema::Ia);
    Ok(())
}
