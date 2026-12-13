//! Orquestração do provisionamento: gerar | plan | apply | check.

use crate::provisionamento::dominio::papeis::{gerar, PAPEIS};
use crate::provisionamento::dominio::plano::{self, Plano};
use crate::provisionamento::erro::{ErroProvisionamento, Result};
use crate::provisionamento::porta::{Aplicador, Catalogo};
use crate::provisionamento::{Comando, Relatorio};

/// Executa um comando do provisionamento.
///
/// `gerar` não toca o backend; `plan` lê o catálogo; `check` falha com drift;
/// `apply` bloqueia com drift, não executa plano vazio e envia `gerar()` uma vez.
pub async fn executar<B>(command: Comando, backend: &B) -> Result<Relatorio>
where
    B: Catalogo + Aplicador,
{
    match command {
        Comando::Gerar => Ok(Relatorio::Renderizado(gerar())),
        Comando::Plano => {
            let observed = backend.observed().await?;
            Ok(Relatorio::Planejado(plano::plan(PAPEIS, &observed)))
        }
        Comando::Conferir => {
            let observed = backend.observed().await?;
            let plano = plano::plan(PAPEIS, &observed);
            if plano.has_drift() {
                return Err(ErroProvisionamento::Desvio(plano.drifts));
            }
            Ok(Relatorio::Planejado(plano))
        }
        Comando::Aplicar => {
            let observed = backend.observed().await?;
            let Plano { steps, drifts } = plano::plan(PAPEIS, &observed);
            if !drifts.is_empty() {
                return Err(ErroProvisionamento::Desvio(drifts));
            }
            if steps.is_empty() {
                return Ok(Relatorio::Aplicado { steps: 0 });
            }
            let steps = steps.len();
            backend.apply(&gerar()).await?;
            Ok(Relatorio::Aplicado { steps })
        }
    }
}
