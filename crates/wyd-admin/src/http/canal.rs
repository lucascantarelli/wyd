//! Rota de configuração de canal (ADM-06, C4 §4.3).
//!
//! O módulo concentra o parser do caminho, a validação de staff/chave e o
//! mapeamento de erro. `http::mod` só reconhece o `PUT` e delega para cá.

use super::{erro_json, obter_corpo, staff_e_chave, Resposta};
use crate::acoes::canal::{coordenadas_validas, CorpoCanal, ErroCanal};
use crate::banco::{Banco, PedidoCanal, ResultadoAcao};

/// Reconhece `/channels/{group_id}/{channel}` e devolve o par.
pub(super) fn caminho_canal(caminho: &str) -> Option<(i64, i64)> {
    let resto = caminho.strip_prefix("/channels/")?;
    let (grupo, canal) = resto.split_once('/')?;
    if grupo.is_empty() || canal.is_empty() || canal.contains('/') {
        return None;
    }
    Some((grupo.parse().ok()?, canal.parse().ok()?))
}

pub(super) async fn tratar_canal(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let (group_id, channel) = match caminho_canal(caminho) {
        Some(par) => par,
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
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
    if !coordenadas_validas(group_id, channel) {
        return erro_canal(ErroCanal::RegraViolacao, trace);
    }

    let pedido = PedidoCanal {
        group_id: group_id as i16,
        channel: channel as i16,
        staff_person_id: staff,
        trace_id: trace.to_string(),
        chave,
        corpo_json,
        corpo,
    };

    match banco.alterar_canal(&pedido).await {
        Ok(ResultadoAcao::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoAcao::Replay { status, corpo }) => {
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

    #[test]
    fn caminho_de_canal_e_reconhecido() {
        assert_eq!(caminho_canal("/channels/1/2"), Some((1, 2)));
        assert_eq!(caminho_canal("/channels/9/10"), Some((9, 10)));
        assert_eq!(caminho_canal("/channels/1/0"), Some((1, 0)));
        assert_eq!(caminho_canal("/channels/1/11"), Some((1, 11)));
        assert_eq!(caminho_canal("/channels/1/999999"), Some((1, 999_999)));
        assert_eq!(caminho_canal("/channels/1"), None);
        assert_eq!(caminho_canal("/channels/1/2/3"), None);
        assert_eq!(caminho_canal("/channels/a/2"), None);
        assert_eq!(caminho_canal("/channels/1/"), None);
    }
}
