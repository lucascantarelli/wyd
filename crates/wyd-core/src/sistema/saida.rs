//! Sistema de saída do tick (`C4`).
//!
//! Fecha a ordem do tick depois da IA: publica o evento `tick` sem origem. A persistência
//! não acontece aqui — o checkpoint é explícito no release da sessão (`LCORE-02`).

use super::{ContextoDoSistema, NomeDoSistema, ResultadoDoSistema};
use crate::porta::eventos::Evento;

/// Registra o passo e publica o evento do tick.
pub fn executar(ctx: &mut ContextoDoSistema<'_>) -> ResultadoDoSistema {
    ctx.marcar_passo(NomeDoSistema::Saida);
    ctx.publicar_evento(Evento {
        assunto: String::from("tick"),
        origem: None,
    });
    Ok(())
}
