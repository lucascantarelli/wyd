//! Despacho do ajuste de carteira.

use super::*;
use crate::aplicacao::caso_de_uso::ajustar_carteira::{executar, Entrada};
use crate::dominio::conta::identificador::IdConta;

pub(super) async fn tratar_carteira_banco(
    requisicao: &str,
    conta: IdConta,
    trace: &str,
    acoes: &dyn crate::aplicacao::porta::acoes::Acoes,
) -> Resposta {
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();

    match executar(
        acoes,
        Entrada {
            conta,
            staff,
            trace: trace.to_string(),
            chave,
            corpo_json,
        },
    )
    .await
    {
        Ok(crate::bootstrap::banco::ResultadoAjuste::Executada(resposta)) => {
            Resposta::nova(200, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoAjuste::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(crate::dominio::carteira::ErroCarteira::IdempotenciaEmExecucao) => {
            erro_json(409, "ADM_IDEMPOTENCY_IN_PROGRESS", trace).com_cabecalho("Retry-After", "1")
        }
        Err(erro) => erro_json(erro.status(), erro.codigo(), trace),
    }
}
