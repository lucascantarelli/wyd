//! Rota de configuração de canal (ADM-06, C4 §4.3).

use super::despacho::staff_e_chave;
use super::requisicao::obter_corpo;
use super::resposta::{erro_json, Resposta};
use crate::aplicacao::caso_de_uso::configurar_canal::{executar, Entrada};
use crate::aplicacao::porta::acoes::Acoes;
use crate::dominio::canal::configuracao::{
    coordenadas_validas, CoordenadaCanal, CorpoCanal, ErroCanal,
};

/// Reconhece `/channels/{group_id}/{channel}` e devolve o par tipado.
pub(super) fn caminho_canal(caminho: &str) -> Option<CoordenadaCanal> {
    let resto = caminho.strip_prefix("/channels/")?;
    let (grupo, canal) = resto.split_once('/')?;
    if grupo.is_empty() || canal.is_empty() || canal.contains('/') {
        return None;
    }
    CoordenadaCanal::novo(grupo.parse().ok()?, canal.parse().ok()?)
}

pub(super) async fn tratar_canal(
    requisicao: &str,
    coordenada: CoordenadaCanal,
    trace: &str,
    acoes: &dyn Acoes,
) -> Resposta {
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoCanal::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_canal(erro, trace),
    };
    if let Err(erro) = corpo.validar() {
        return erro_canal(erro, trace);
    }
    if !coordenadas_validas(i64::from(coordenada.grupo()), i64::from(coordenada.canal())) {
        return erro_canal(ErroCanal::RegraViolacao, trace);
    }

    match executar(
        acoes,
        Entrada {
            coordenada,
            staff,
            trace: trace.to_string(),
            chave,
            corpo_json,
        },
    )
    .await
    {
        Ok(crate::bootstrap::banco::ResultadoCanal::Executada(resposta)) => {
            // ResultadoCanal is ResultadoAcao<RespostaCanal>; Executada wraps RespostaCanal
            Resposta::nova(200, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoCanal::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_canal(erro, trace),
    }
}

fn erro_canal(erro: ErroCanal, trace: &str) -> Resposta {
    if erro == ErroCanal::IdempotenciaEmExecucao {
        erro_json(409, "ADM_IDEMPOTENCY_IN_PROGRESS", trace).com_cabecalho("Retry-After", "1")
    } else {
        erro_json(erro.status(), erro.codigo(), trace)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn par(caminho: &str) -> Option<(i16, i16)> {
        caminho_canal(caminho).map(|coordenada| (coordenada.grupo(), coordenada.canal()))
    }

    #[test]
    fn caminho_de_canal_e_reconhecido() {
        assert_eq!(par("/channels/1/2"), Some((1, 2)));
        assert_eq!(par("/channels/9/10"), Some((9, 10)));
    }
}
