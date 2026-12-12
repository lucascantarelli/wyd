//! Rota de provisionamento de conta de jogo (`POST /accounts`, `RF-POR-004`).

use super::requisicao::{obter_corpo, obter_header};
use super::resposta::{erro_json, Resposta};
use crate::aplicacao::caso_de_uso::criar_conta::{executar, Entrada};
use crate::aplicacao::porta::acoes::Acoes;
use crate::dominio::conta::cadastro::CorpoConta;
use crate::dominio::conta::ErroConta;
use crate::dominio::idempotencia::chave::chave_valida;

/// Reconhece `POST /accounts`, sem id no caminho.
pub(super) fn eh_conta(caminho: &str) -> bool {
    caminho == "/accounts"
}

/// Trata o provisionamento, mapeando erro para o envelope do contrato C4.
pub(super) async fn tratar_conta(requisicao: &str, trace: &str, acoes: &dyn Acoes) -> Resposta {
    let pessoa = match obter_header(requisicao, "x-person-id")
        .and_then(|valor| valor.trim().parse::<i64>().ok())
        .filter(|pessoa| *pessoa > 0)
    {
        Some(pessoa) => pessoa,
        None => return erro_json(400, "ADM_INVALID_HEADER", trace),
    };
    let chave = match obter_header(requisicao, "idempotency-key") {
        None => return erro_json(428, "ADM_IDEMPOTENCY_REQUIRED", trace),
        Some(chave) if !chave_valida(chave.trim()) => {
            return erro_json(400, "ADM_INVALID_HEADER", trace);
        }
        Some(chave) => chave.trim().to_string(),
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoConta::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_json(erro.status(), erro.codigo(), trace),
    };
    if corpo.person_id != pessoa {
        return erro_json(400, "ADM_INVALID_HEADER", trace);
    }
    if let Err(erro) = corpo.validar() {
        return erro_json(erro.status(), erro.codigo(), trace);
    }

    match executar(
        acoes,
        Entrada {
            pessoa,
            trace: trace.to_string(),
            chave,
            corpo_json,
        },
    )
    .await
    {
        Ok(crate::bootstrap::banco::ResultadoConta::Executada(resposta)) => {
            Resposta::nova(201, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoConta::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(ErroConta::IdempotenciaEmExecucao) => {
            erro_json(409, "ADM_IDEMPOTENCY_IN_PROGRESS", trace).com_cabecalho("Retry-After", "1")
        }
        Err(erro) => erro_json(erro.status(), erro.codigo(), trace),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_o_caminho_exato_e_reconhecido() {
        assert!(eh_conta("/accounts"));
        assert!(!eh_conta("/accounts/"));
        assert!(!eh_conta("/accounts/1"));
        assert!(!eh_conta("/accounts/1/moderation"));
    }
}
