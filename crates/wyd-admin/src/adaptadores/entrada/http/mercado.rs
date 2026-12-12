//! Rotas de custódia do mercado (ADM-10, C4 §4.9–§4.12).

use super::requisicao::{obter_corpo, obter_header};
use super::resposta::{erro_json, Resposta};
use crate::aplicacao::caso_de_uso::cancelar_custodia::{
    executar as executar_cancelamento, Entrada as EntradaCancelamento,
};
use crate::aplicacao::caso_de_uso::custodiar_item::{
    executar as executar_custodia, Entrada as EntradaCustodia,
};
use crate::aplicacao::caso_de_uso::devolver_custodia::{
    executar as executar_devolucao, Entrada as EntradaDevolucao,
};
use crate::aplicacao::caso_de_uso::entregar_custodia::{
    executar as executar_entrega, Entrada as EntradaEntrega,
};
use crate::aplicacao::porta::acoes::Acoes;
use crate::dominio::conta::identificador::IdPersonagem;
use crate::dominio::idempotencia::chave::chave_valida;
use crate::dominio::mercado::custodia::IdCustodia;
use crate::dominio::mercado::entrega::{CorpoCancelamento, CorpoDevolucao, CorpoEntrega};
use crate::dominio::mercado::ErroMercado;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RotaEscrow {
    Entregar,
    Devolver,
    Cancelar,
}

pub(super) fn caminho_custodia(caminho: &str) -> Option<IdPersonagem> {
    let resto = caminho.strip_prefix("/characters/")?;
    let id = resto.strip_suffix("/escrow")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    IdPersonagem::novo(id.parse::<i64>().ok()?)
}

pub(super) fn caminho_escrow(caminho: &str) -> Option<(IdCustodia, RotaEscrow)> {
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
    Some((IdCustodia::novo(id.parse::<i64>().ok()?)?, rota))
}

pub(super) async fn tratar_custodia(
    requisicao: &str,
    personagem: IdPersonagem,
    trace: &str,
    acoes: &dyn Acoes,
) -> Resposta {
    let (ator, chave) = match ator_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();

    match executar_custodia(
        acoes,
        EntradaCustodia {
            personagem,
            ator,
            trace: trace.to_string(),
            chave,
            corpo_json: corpo_json.clone(),
        },
    )
    .await
    {
        Ok(crate::bootstrap::banco::ResultadoCustodia::Executada(resposta)) => {
            Resposta::nova(200, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoCustodia::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_mercado(erro, trace),
    }
}

pub(super) async fn tratar_escrow(
    requisicao: &str,
    custodia: IdCustodia,
    rota: RotaEscrow,
    trace: &str,
    acoes: &dyn Acoes,
) -> Resposta {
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
            if let Err(erro) = corpo.validar() {
                return erro_mercado(erro, trace);
            }
            match executar_entrega(
                acoes,
                EntradaEntrega {
                    custodia,
                    ator,
                    trace: trace.to_string(),
                    chave,
                    corpo_json,
                },
            )
            .await
            {
                Ok(crate::bootstrap::banco::ResultadoMovimento::Executada(resposta)) => {
                    Resposta::nova(200, resposta.para_json())
                }
                Ok(crate::bootstrap::banco::ResultadoMovimento::Replay { status, corpo }) => {
                    Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
                }
                Err(erro) => erro_mercado(erro, trace),
            }
        }
        RotaEscrow::Devolver => {
            let corpo = match CorpoDevolucao::de_json(&corpo_json) {
                Ok(corpo) => corpo,
                Err(erro) => return erro_mercado(erro, trace),
            };
            if let Err(erro) = corpo.validar() {
                return erro_mercado(erro, trace);
            }
            match executar_devolucao(
                acoes,
                EntradaDevolucao {
                    custodia,
                    ator,
                    trace: trace.to_string(),
                    chave,
                    corpo_json,
                },
            )
            .await
            {
                Ok(crate::bootstrap::banco::ResultadoMovimento::Executada(resposta)) => {
                    Resposta::nova(200, resposta.para_json())
                }
                Ok(crate::bootstrap::banco::ResultadoMovimento::Replay { status, corpo }) => {
                    Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
                }
                Err(erro) => erro_mercado(erro, trace),
            }
        }
        RotaEscrow::Cancelar => {
            let corpo = match CorpoCancelamento::de_json(&corpo_json) {
                Ok(corpo) => corpo,
                Err(erro) => return erro_mercado(erro, trace),
            };
            if let Err(erro) = corpo.validar() {
                return erro_mercado(erro, trace);
            }
            match executar_cancelamento(
                acoes,
                EntradaCancelamento {
                    custodia,
                    ator,
                    trace: trace.to_string(),
                    chave,
                    corpo_json,
                },
            )
            .await
            {
                Ok(crate::bootstrap::banco::ResultadoMovimento::Executada(resposta)) => {
                    Resposta::nova(200, resposta.para_json())
                }
                Ok(crate::bootstrap::banco::ResultadoMovimento::Replay { status, corpo }) => {
                    Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
                }
                Err(erro) => erro_mercado(erro, trace),
            }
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

    fn personagem(caminho: &str) -> Option<i64> {
        caminho_custodia(caminho).map(IdPersonagem::valor)
    }

    fn escrow(caminho: &str) -> Option<(i64, RotaEscrow)> {
        caminho_escrow(caminho).map(|(id, rota)| (id.valor(), rota))
    }

    #[test]
    fn rotas_de_custodia_sao_reconhecidas() {
        assert_eq!(personagem("/characters/7/escrow"), Some(7));
        assert_eq!(personagem("/characters/7/escrow/"), None);
        assert_eq!(
            escrow("/escrows/91/deliver"),
            Some((91, RotaEscrow::Entregar))
        );
        assert_eq!(
            escrow("/escrows/91/return"),
            Some((91, RotaEscrow::Devolver))
        );
        assert_eq!(
            escrow("/escrows/91/cancel"),
            Some((91, RotaEscrow::Cancelar))
        );
        assert_eq!(escrow("/escrows/91/outro"), None);
    }
}
