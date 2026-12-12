//! Rotas de kick e broadcast (ADM-08, C4 §4.4/§4.5).

use super::despacho::staff_e_chave;
use super::requisicao::obter_corpo;
use super::resposta::{erro_json, Resposta};
use crate::aplicacao::caso_de_uso::expulsar_sessao::{
    executar as executar_kick, Entrada as EntradaKick,
};
use crate::aplicacao::caso_de_uso::transmitir::{
    executar as executar_broadcast, Entrada as EntradaBroadcast,
};
use crate::aplicacao::porta::acoes::Acoes;
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::dominio::controle::expulsao::{CorpoKick, IdSessao};
use crate::dominio::controle::transmissao::CorpoBroadcast;
use crate::dominio::controle::ErroControle;

/// Reconhece `/sessions/{id}/kick` e devolve a sessão tipada.
pub(super) fn caminho_kick(caminho: &str) -> Option<IdSessao> {
    let resto = caminho.strip_prefix("/sessions/")?;
    let id = resto.strip_suffix("/kick")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    IdSessao::novo(id.parse::<i64>().ok()?)
}

/// Reconhece `POST /broadcasts`.
pub(super) fn eh_broadcast(caminho: &str) -> bool {
    caminho == "/broadcasts"
}

pub(super) async fn tratar_kick(
    requisicao: &str,
    sessao: IdSessao,
    trace: &str,
    acoes: &dyn Acoes,
    controle: &dyn ControleRemoto,
) -> Resposta {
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

    match executar_kick(
        acoes,
        controle,
        EntradaKick {
            sessao,
            staff,
            trace: trace.to_string(),
            chave,
            corpo_json,
        },
    )
    .await
    {
        Ok(crate::bootstrap::banco::ResultadoKick::Executada(resposta)) => {
            Resposta::nova(200, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoKick::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(erro) => erro_controle(erro, trace),
    }
}

pub(super) async fn tratar_broadcast(
    requisicao: &str,
    trace: &str,
    acoes: &dyn Acoes,
    controle: &dyn ControleRemoto,
) -> Resposta {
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

    match executar_broadcast(
        acoes,
        controle,
        EntradaBroadcast {
            staff,
            trace: trace.to_string(),
            chave,
            corpo_json,
        },
    )
    .await
    {
        Ok(crate::bootstrap::banco::ResultadoBroadcast::Executada(resposta)) => {
            Resposta::nova(200, resposta.para_json())
        }
        Ok(crate::bootstrap::banco::ResultadoBroadcast::Replay { status, corpo }) => {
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
        assert_eq!(
            caminho_kick("/sessions/88/kick").map(IdSessao::valor),
            Some(88)
        );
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
