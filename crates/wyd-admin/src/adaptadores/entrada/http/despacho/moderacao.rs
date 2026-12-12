//! Despacho da moderação com ou sem banco.

use super::*;
use crate::aplicacao::caso_de_uso::moderar_conta::{executar, Entrada};
use crate::aplicacao::porta::relogio::Relogio;
use crate::dominio::conta::identificador::IdConta;

pub(super) async fn tratar_moderacao_banco(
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
        Ok(crate::bootstrap::banco::ResultadoModeracao::Executada(resposta)) => {
            Resposta::nova(200, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoModeracao::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(crate::dominio::moderacao::ErroModeracao::IdempotenciaEmExecucao) => {
            erro_json(409, "ADM_IDEMPOTENCY_IN_PROGRESS", trace).com_cabecalho("Retry-After", "1")
        }
        Err(erro) => erro_json(erro.status(), erro.codigo(), trace),
    }
}

pub(super) fn tratar_moderacao(
    requisicao: &str,
    conta: IdConta,
    trace: &str,
    idempotencia: &mut RegistroIdempotencia,
    moderacao: &mut RepositorioModeracao,
    relogio: &dyn Relogio,
) -> Resposta {
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_texto = obter_corpo(requisicao);
    let contexto = ContextoIdempotencia::novo(
        "portal",
        "POST",
        "/accounts/{id}/moderation",
        chave,
        corpo_texto,
    );
    match idempotencia.begin(&contexto) {
        Ok(Inicio::Replay { status, corpo }) => {
            return Resposta::nova(status, corpo);
        }
        Ok(Inicio::Executar) => {}
        Err(erro) => return erro_json(erro.status(), erro.codigo(), trace),
    }

    let corpo = match CorpoModeracao::de_json(corpo_texto) {
        Ok(corpo) => corpo,
        Err(erro) => {
            let _ = idempotencia.fail(&contexto);
            return erro_json(erro.status(), erro.codigo(), trace);
        }
    };

    match moderacao.moderar(conta.valor(), staff, &corpo, trace, &relogio.agora()) {
        Ok(resposta) => {
            let corpo = resposta.para_json();
            let _ = idempotencia.complete(&contexto, 200, corpo.clone());
            Resposta::nova(200, corpo)
        }
        Err(erro) => {
            let _ = idempotencia.fail(&contexto);
            erro_json(erro.status(), erro.codigo(), trace)
        }
    }
}
