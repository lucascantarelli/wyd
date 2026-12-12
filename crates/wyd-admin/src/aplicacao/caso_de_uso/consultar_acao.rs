//! Caso de uso: consultar a ação gravada pela chave.

use crate::aplicacao::porta::acoes::Acoes;
use crate::bootstrap::banco::{ErroBanco, EstadoAcao};
use crate::dominio::idempotencia::chave::ChaveAcao;

/// Executa a consulta.
pub async fn executar(
    acoes: &dyn Acoes,
    chave: &ChaveAcao,
) -> Result<Option<EstadoAcao>, ErroBanco> {
    acoes.consultar_acao(chave.valor()).await
}
