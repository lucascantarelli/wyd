//! Rotas de imposto e preço (ADM-07, C4 §4.6/§4.7).
//!
//! O módulo concentra o parser dos dois caminhos, a validação de staff/chave e
//! o mapeamento de erro. `http::mod` só reconhece os `PUT` e delega para cá.

use super::{erro_json, obter_corpo, staff_e_chave, Resposta};
use crate::acoes::economia::{CorpoImposto, CorpoPreco, ErroEconomia};
use crate::banco::{Banco, PedidoImposto, PedidoPreco, ResultadoAcao};

/// Reconhece `/cities/{code}/tax` e devolve o código.
pub(super) fn caminho_imposto(caminho: &str) -> Option<&str> {
    let resto = caminho.strip_prefix("/cities/")?;
    let code = resto.strip_suffix("/tax")?;
    if code.is_empty() || code.contains('/') {
        return None;
    }
    Some(code)
}

/// Reconhece `/items/{item_index}/prices/{npc_id}` e devolve o par.
pub(super) fn caminho_preco(caminho: &str) -> Option<(i64, i64)> {
    let resto = caminho.strip_prefix("/items/")?;
    let (item, npc) = resto.split_once("/prices/")?;
    if item.is_empty() || npc.is_empty() || npc.contains('/') {
        return None;
    }
    Some((item.parse().ok()?, npc.parse().ok()?))
}

pub(super) async fn tratar_imposto(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let code = match caminho_imposto(caminho) {
        Some(code) => code.to_string(),
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoImposto::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_economia(erro, trace),
    };
    if let Err(erro) = corpo.validar() {
        return erro_economia(erro, trace);
    }

    let pedido = PedidoImposto {
        code,
        staff_person_id: staff,
        trace_id: trace.to_string(),
        chave,
        corpo_json,
        corpo,
    };

    match banco.alterar_imposto(&pedido).await {
        Ok(ResultadoAcao::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoAcao::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_economia(erro, trace),
    }
}

pub(super) async fn tratar_preco(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let (item_index, npc_id) = match caminho_preco(caminho) {
        Some(par) => par,
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
    let (Ok(item_index), Ok(npc_id)) = (i32::try_from(item_index), i32::try_from(npc_id)) else {
        return erro_json(404, "ADM_NOT_FOUND", trace);
    };
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoPreco::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_economia(erro, trace),
    };
    if let Err(erro) = corpo.validar() {
        return erro_economia(erro, trace);
    }

    let pedido = PedidoPreco {
        item_index,
        npc_id,
        staff_person_id: staff,
        trace_id: trace.to_string(),
        chave,
        corpo_json,
        corpo,
    };

    match banco.alterar_preco(&pedido).await {
        Ok(ResultadoAcao::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoAcao::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_economia(erro, trace),
    }
}

fn erro_economia(erro: ErroEconomia, trace: &str) -> Resposta {
    if erro == ErroEconomia::IdempotenciaEmExecucao {
        erro_json(409, "ADM_IDEMPOTENCY_IN_PROGRESS", trace).com_cabecalho("Retry-After", "1")
    } else {
        erro_json(erro.status(), erro.codigo(), trace)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caminho_de_imposto_e_reconhecido() {
        assert_eq!(caminho_imposto("/cities/armia/tax"), Some("armia"));
        assert_eq!(caminho_imposto("/cities/noatun/tax"), Some("noatun"));
        assert_eq!(caminho_imposto("/cities//tax"), None);
        assert_eq!(caminho_imposto("/cities/armia/tax/"), None);
        assert_eq!(caminho_imposto("/cities/armia"), None);
        assert_eq!(caminho_imposto("/cities/armia/outro"), None);
    }

    #[test]
    fn caminho_de_preco_e_reconhecido() {
        assert_eq!(caminho_preco("/items/100/prices/7"), Some((100, 7)));
        assert_eq!(caminho_preco("/items/0/prices/0"), Some((0, 0)));
        assert_eq!(caminho_preco("/items/-1/prices/7"), Some((-1, 7)));
        assert_eq!(caminho_preco("/items/100/prices"), None);
        assert_eq!(caminho_preco("/items//prices/7"), None);
        assert_eq!(caminho_preco("/items/100/prices/"), None);
        assert_eq!(caminho_preco("/items/100/prices/7/8"), None);
        assert_eq!(caminho_preco("/items/a/prices/7"), None);
        assert_eq!(caminho_preco("/items/100/precos/7"), None);
    }
}
