//! Fechamento da captura: marca o desfecho, grava o `END`, verifica e avisa a CLI.

use std::sync::mpsc::Sender;

use super::wydcap::{self, Resumo};
use super::{Config, Contexto, Erro, Evento};

/// Marca o desfecho, grava o `END`, verifica o arquivo e devolve o resumo.
///
/// A marca é explícita porque as fases não usam a mesma: o `stop`/`abort` na escuta marca
/// `capture_stop`, o timeout marca `timeout` e o fim do proxy marca o motivo.
pub(super) fn fechar(
    ctx: &mut Contexto<'_>,
    client_sha256: &str,
    marca: &str,
    completo: bool,
    motivo: &str,
) -> Result<Resumo, Erro> {
    if ctx.gravador.marcas().last().map(String::as_str) != Some(marca) {
        ctx.gravador.marca(marca)?;
    }
    ctx.gravador.fim(completo, motivo, client_sha256)?;
    Ok(wydcap::verificar(ctx.caminho)?)
}

/// Fecha e publica o desfecho para a CLI.
pub(super) fn fechar_com_aviso(
    ctx: &mut Contexto<'_>,
    cfg: &Config,
    eventos: &Sender<Evento>,
    marca: &str,
    completo: bool,
    motivo: &str,
) -> Result<Resumo, Erro> {
    let resumo = fechar(ctx, &cfg.client_sha256, marca, completo, motivo)?;
    let _ = eventos.send(Evento::Closed {
        completo,
        motivo: motivo.to_string(),
    });
    Ok(resumo)
}
