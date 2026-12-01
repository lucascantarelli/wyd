//! Rotas de custódia do mercado (ADM-10, C4 §4.9–§4.12).
//!
//! O módulo concentra os parsers de caminho, a validação de ator/chave e o
//! mapeamento de erro das quatro rotas. `http::mod` apenas reconhece a rota e
//! delega para cá.

use super::{erro_json, obter_corpo, obter_header, Resposta};
use crate::acoes::mercado::{
    CorpoCancelamento, CorpoCustodia, CorpoDevolucao, CorpoEntrega, ErroMercado,
};
use crate::banco::{
    Banco, PedidoCustodia, PedidoMovimento, ResultadoAcao, ResultadoCustodia, ResultadoMovimento,
};
use crate::idempotencia::chave_valida;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RotaEscrow {
    Entregar,
    Devolver,
    Cancelar,
}

pub(super) fn caminho_custodia(caminho: &str) -> Option<i64> {
    let resto = caminho.strip_prefix("/characters/")?;
    let id = resto.strip_suffix("/escrow")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    id.parse::<i64>().ok()
}

pub(super) fn caminho_escrow(caminho: &str) -> Option<(i64, RotaEscrow)> {
    let resto = caminho.strip_prefix("/escrows/")?;
    let (id, acao) = resto.split_once('/')?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    let rota = match acao {
        "deliver" => RotaEscrow::Entregar,
        "return" => RotaEscrow::Devolver,
        "cancel" => RotaEscrow::Cancelar,
        _ => return None,
    };
    Some((id.parse::<i64>().ok()?, rota))
}

pub(super) async fn tratar_custodia(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let character_id = match caminho_custodia(caminho) {
        Some(id) => id,
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
    let (ator, chave) = match ator_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoCustodia::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_mercado(erro, trace),
    };
    let pedido = PedidoCustodia {
        character_id,
        ator_conta_id: ator,
        trace_id: trace.to_string(),
        chave,
        corpo_json,
        corpo,
    };

    resposta_custodia(banco.custodiar(&pedido).await, trace)
}

pub(super) async fn tratar_escrow(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let (escrow_id, rota) = match caminho_escrow(caminho) {
        Some((escrow_id, rota)) => (escrow_id, rota),
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
    let (ator, chave) = match ator_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };
    let corpo_json = obter_corpo(requisicao).to_string();

    match rota {
        RotaEscrow::Entregar => {
            let corpo = match CorpoEntrega::de_json(&corpo_json) {
                Ok(corpo) => corpo,
                Err(erro) => return erro_mercado(erro, trace),
            };
            let pedido = PedidoMovimento {
                escrow_id,
                ator_conta_id: ator,
                trace_id: trace.to_string(),
                chave,
                corpo_json,
                corpo,
            };
            resposta_movimento(banco.entregar(&pedido).await, trace)
        }
        RotaEscrow::Devolver => {
            let corpo = match CorpoDevolucao::de_json(&corpo_json) {
                Ok(corpo) => corpo,
                Err(erro) => return erro_mercado(erro, trace),
            };
            let pedido = PedidoMovimento {
                escrow_id,
                ator_conta_id: ator,
                trace_id: trace.to_string(),
                chave,
                corpo_json,
                corpo,
            };
            resposta_movimento(banco.devolver(&pedido).await, trace)
        }
        RotaEscrow::Cancelar => {
            let corpo = match CorpoCancelamento::de_json(&corpo_json) {
                Ok(corpo) => corpo,
                Err(erro) => return erro_mercado(erro, trace),
            };
            let pedido = PedidoMovimento {
                escrow_id,
                ator_conta_id: ator,
                trace_id: trace.to_string(),
                chave,
                corpo_json,
                corpo,
            };
            resposta_movimento(banco.cancelar(&pedido).await, trace)
        }
    }
}

fn ator_e_chave(requisicao: &str, trace: &str) -> Result<(i64, String), Resposta> {
    if obter_header(requisicao, "x-staff-person-id").is_some() {
        return Err(erro_json(403, "ADM_FORBIDDEN", trace));
    }
    let ator = obter_header(requisicao, "x-actor-account-id")
        .and_then(|valor| valor.trim().parse::<i64>().ok())
        .filter(|ator| *ator > 0)
        .ok_or_else(|| erro_json(400, "ADM_INVALID_HEADER", trace))?;
    let chave = match obter_header(requisicao, "idempotency-key") {
        None => return Err(erro_json(428, "ADM_IDEMPOTENCY_REQUIRED", trace)),
        Some(chave) if !chave_valida(chave.trim()) => {
            return Err(erro_json(400, "ADM_INVALID_HEADER", trace))
        }
        Some(chave) => chave.trim().to_string(),
    };
    Ok((ator, chave))
}

fn resposta_custodia(resultado: Result<ResultadoCustodia, ErroMercado>, trace: &str) -> Resposta {
    match resultado {
        Ok(ResultadoAcao::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoAcao::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_mercado(erro, trace),
    }
}

fn resposta_movimento(resultado: Result<ResultadoMovimento, ErroMercado>, trace: &str) -> Resposta {
    match resultado {
        Ok(ResultadoAcao::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoAcao::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_mercado(erro, trace),
    }
}

fn erro_mercado(erro: ErroMercado, trace: &str) -> Resposta {
    if erro == ErroMercado::IdempotenciaEmExecucao {
        erro_json(409, "ADM_IDEMPOTENCY_IN_PROGRESS", trace).com_cabecalho("Retry-After", "1")
    } else {
        erro_json(erro.status(), erro.codigo(), trace)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn rotas_de_custodia_sao_reconhecidas() {
        assert_eq!(caminho_custodia("/characters/7/escrow"), Some(7));
        assert_eq!(caminho_custodia("/characters/7/escrow/"), None);
        assert_eq!(
            caminho_escrow("/escrows/91/deliver"),
            Some((91, RotaEscrow::Entregar))
        );
        assert_eq!(
            caminho_escrow("/escrows/91/return"),
            Some((91, RotaEscrow::Devolver))
        );
        assert_eq!(
            caminho_escrow("/escrows/91/cancel"),
            Some((91, RotaEscrow::Cancelar))
        );
        assert_eq!(caminho_escrow("/escrows/91/outro"), None);
    }
}
