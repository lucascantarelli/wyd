//! Rotas de imposto e preço (ADM-07, C4 §4.6/§4.7).

use super::despacho::staff_e_chave;
use super::requisicao::obter_corpo;
use super::resposta::{erro_json, Resposta};
use crate::aplicacao::caso_de_uso::definir_imposto::{
    executar as executar_imposto, Entrada as EntradaImposto,
};
use crate::aplicacao::caso_de_uso::definir_preco::{
    executar as executar_preco, Entrada as EntradaPreco,
};
use crate::aplicacao::porta::acoes::Acoes;
use crate::dominio::economia::imposto::{CodigoCidade, CorpoImposto};
use crate::dominio::economia::preco::{CorpoPreco, IdNpc, IndiceItem};
use crate::dominio::economia::ErroEconomia;

/// Reconhece `/cities/{code}/tax` e devolve o código tipado.
pub(super) fn caminho_imposto(caminho: &str) -> Option<CodigoCidade> {
    let resto = caminho.strip_prefix("/cities/")?;
    CodigoCidade::novo(resto.strip_suffix("/tax")?)
}

/// Reconhece `/items/{item_index}/prices/{npc_id}` e devolve o par tipado.
pub(super) fn caminho_preco(caminho: &str) -> Option<(IndiceItem, IdNpc)> {
    let resto = caminho.strip_prefix("/items/")?;
    let (item, npc) = resto.split_once("/prices/")?;
    if item.is_empty() || npc.is_empty() || npc.contains('/') {
        return None;
    }
    Some((
        IndiceItem::novo(item.parse().ok()?)?,
        IdNpc::novo(npc.parse().ok()?)?,
    ))
}

pub(super) async fn tratar_imposto(
    requisicao: &str,
    code: CodigoCidade,
    trace: &str,
    acoes: &dyn Acoes,
) -> Resposta {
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

    match executar_imposto(
        acoes,
        EntradaImposto {
            cidade: code,
            staff,
            trace: trace.to_string(),
            chave,
            corpo_json,
        },
    )
    .await
    {
        Ok(crate::bootstrap::banco::ResultadoImposto::Executada(resposta)) => {
            Resposta::nova(200, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoImposto::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_economia(erro, trace),
    }
}

pub(super) async fn tratar_preco(
    requisicao: &str,
    item: IndiceItem,
    npc: IdNpc,
    trace: &str,
    acoes: &dyn Acoes,
) -> Resposta {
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

    match executar_preco(
        acoes,
        EntradaPreco {
            item,
            npc,
            staff,
            trace: trace.to_string(),
            chave,
            corpo_json,
        },
    )
    .await
    {
        Ok(crate::bootstrap::banco::ResultadoPreco::Executada(resposta)) => {
            Resposta::nova(200, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoPreco::Replay { status, corpo }) => {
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
        assert!(caminho_imposto("/cities/1/tax").is_some());
        assert!(caminho_imposto("/cities/1/tax/").is_none());
    }

    #[test]
    fn caminho_de_preco_e_reconhecido() {
        assert!(caminho_preco("/items/1/prices/2").is_some());
        assert!(caminho_preco("/items/1/prices/2/x").is_none());
    }
}
