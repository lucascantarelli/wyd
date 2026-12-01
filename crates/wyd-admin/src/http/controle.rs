//! Rotas de kick e broadcast (ADM-08, C4 §4.4/§4.5).
//!
//! O módulo concentra o parser dos dois caminhos, a validação de staff/chave, o
//! log da nota do kick e o mapeamento de erro. `http::mod` reconhece as rotas e
//! delega para cá; a regra e a escrita ficam em `acoes::controle` e
//! `banco::controle`.

use super::{erro_json, obter_corpo, staff_e_chave, Resposta};
use crate::acoes::controle::{CorpoBroadcast, CorpoKick, ErroControle};
use crate::banco::{Banco, PedidoBroadcast, PedidoKick, ResultadoAcao};
use crate::server::CanalControle;
use serde_json::json;

/// Reconhece `/sessions/{id}/kick` e devolve o id.
pub(super) fn caminho_kick(caminho: &str) -> Option<i64> {
    let resto = caminho.strip_prefix("/sessions/")?;
    let id = resto.strip_suffix("/kick")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    id.parse::<i64>().ok().filter(|id| *id > 0)
}

/// Reconhece `POST /broadcasts`.
pub(super) fn eh_broadcast(caminho: &str) -> bool {
    caminho == "/broadcasts"
}

pub(super) async fn tratar_kick(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
    controle: &dyn CanalControle,
) -> Resposta {
    let session_id = match caminho_kick(caminho) {
        Some(id) => id,
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoKick::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_controle(erro, trace),
    };
    if let Err(erro) = corpo.validar() {
        return erro_controle(erro, trace);
    }
    if let Some(nota) = corpo.note.as_deref() {
        // A nota é operacional e fica no log do admin, nunca em `game.session`.
        eprintln!(
            "event=admin.session.kick.note {}",
            json!({ "trace_id": trace, "session_id": session_id, "note": nota })
        );
    }

    let pedido = PedidoKick {
        session_id,
        staff_person_id: staff,
        trace_id: trace.to_string(),
        chave,
        corpo_json,
        corpo,
    };

    match banco.expulsar_sessao(controle, &pedido).await {
        Ok(ResultadoAcao::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoAcao::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_controle(erro, trace),
    }
}

pub(super) async fn tratar_broadcast(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
    controle: &dyn CanalControle,
) -> Resposta {
    if !eh_broadcast(caminho) {
        return erro_json(404, "ADM_NOT_FOUND", trace);
    }
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoBroadcast::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_controle(erro, trace),
    };
    if let Err(erro) = corpo.validar() {
        return erro_controle(erro, trace);
    }

    let pedido = PedidoBroadcast {
        staff_person_id: staff,
        trace_id: trace.to_string(),
        chave,
        corpo_json,
        corpo,
    };

    match banco.publicar_broadcast(controle, &pedido).await {
        Ok(ResultadoAcao::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoAcao::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_controle(erro, trace),
    }
}

fn erro_controle(erro: ErroControle, trace: &str) -> Resposta {
    if erro == ErroControle::IdempotenciaEmExecucao {
        return erro_json(409, erro.codigo(), trace).com_cabecalho("Retry-After", "1");
    }
    erro_json(erro.status(), erro.codigo(), trace)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caminhos_do_contrato_sao_reconhecidos() {
        assert_eq!(caminho_kick("/sessions/88/kick"), Some(88));
        assert_eq!(caminho_kick("/sessions/0/kick"), None);
        assert_eq!(caminho_kick("/sessions/88"), None);
        assert_eq!(caminho_kick("/sessions/88/kick/x"), None);
        assert!(eh_broadcast("/broadcasts"));
        assert!(!eh_broadcast("/broadcasts/1"));
    }

    #[test]
    fn erro_de_controle_usa_envelope_do_contrato() {
        let resposta = erro_controle(ErroControle::IdempotenciaEmExecucao, "trace-1");
        assert_eq!(resposta.status, 409);
        assert!(resposta.corpo.contains("ADM_IDEMPOTENCY_IN_PROGRESS"));
        assert_eq!(
            resposta.cabecalhos,
            vec![("Retry-After".to_string(), "1".to_string())]
        );
    }
}
