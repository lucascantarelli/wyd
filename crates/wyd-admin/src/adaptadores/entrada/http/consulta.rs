//! Consulta da ação gravada pela chave (`GET /actions/{key}`, C4 §4.13).

use super::resposta::Resposta;
use crate::aplicacao::caso_de_uso::consultar_acao::executar;
use crate::aplicacao::porta::acoes::Acoes;
use crate::aplicacao::servico::idempotencia::RegistroIdempotencia;
use crate::bootstrap::banco::EstadoAcao;
use crate::dominio::idempotencia::chave::ChaveAcao;

/// Lê a ação gravada no banco pela chave já reconhecida.
pub(super) async fn consultar_banco(chave: &ChaveAcao, acoes: &dyn Acoes) -> Resposta {
    if !chave.valida() {
        return Resposta::nova(400, "{\"erro\":\"ADM_INVALID_HEADER\"}");
    }
    match executar(acoes, chave).await {
        Ok(Some(EstadoAcao::Concluida { status, corpo })) => Resposta::nova(status, corpo),
        Ok(Some(EstadoAcao::Falha)) => Resposta::nova(200, "{\"state\":\"failed\"}"),
        Ok(None) => Resposta::nova(404, "{\"erro\":\"rota\"}"),
        Err(_) => Resposta::nova(503, "{\"erro\":\"ADM_DB_UNAVAILABLE\"}"),
    }
}

/// Lê a ação gravada no registro em memória, quando há registro.
pub(super) fn consultar_memoria(
    chave: &ChaveAcao,
    registro: Option<&RegistroIdempotencia>,
) -> Option<Resposta> {
    if !chave.valida() {
        return Some(Resposta::nova(400, "{\"erro\":\"ADM_INVALID_HEADER\"}"));
    }
    let gravada = registro?.consultar_por_chave(chave.valor())?;
    Some(Resposta::nova(gravada.status, gravada.corpo))
}
