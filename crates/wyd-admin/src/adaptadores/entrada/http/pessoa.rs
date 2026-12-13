//! Rotas da sessão revogável do portal (`G3`).
//!
//! O portal assina o cookie e manda o hash do `jti`; o gateway grava, lê e revoga a linha de
//! `portal.person_session`. Caminho plano e recurso no plural, como o resto do contrato.
//!
//! - `POST /portal-sessions`
//! - `GET|DELETE /portal-sessions/{token_hash}`
//! - `GET|DELETE /portal-persons/{id}/sessions`
//! - `DELETE /portal-persons/{id}/sessions/{session_id}`

use super::requisicao::obter_corpo;
use super::resposta::{erro_contrato, Resposta};
use crate::aplicacao::porta::acoes::Acoes;
use crate::dominio::pessoa::sessao::{hash_valido, CorpoSessao, ErroPessoa};
use serde_json::json;

/// Reconhece `POST /portal-sessions`.
pub(super) fn eh_colecao(caminho: &str) -> bool {
    caminho == "/portal-sessions"
}

/// Reconhece `/portal-sessions/{token_hash}` e devolve o hash.
pub(super) fn caminho_hash(caminho: &str) -> Option<String> {
    let resto = caminho.strip_prefix("/portal-sessions/")?;
    if resto.contains('/') || !hash_valido(resto) {
        return None;
    }
    Some(resto.to_string())
}

/// Reconhece `/portal-persons/{id}/sessions` e devolve a conta.
pub(super) fn caminho_lista(caminho: &str) -> Option<i64> {
    let resto = caminho.strip_prefix("/portal-persons/")?;
    let id = resto.strip_suffix("/sessions")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    id.parse::<i64>().ok().filter(|id| *id > 0)
}

/// Reconhece `/portal-persons/{id}/sessions/{session_id}`.
pub(super) fn caminho_sessao_da_pessoa(caminho: &str) -> Option<(i64, i64)> {
    let resto = caminho.strip_prefix("/portal-persons/")?;
    let (id, sessao) = resto.split_once("/sessions/")?;
    if id.is_empty() || sessao.is_empty() || sessao.contains('/') {
        return None;
    }
    let conta = id.parse::<i64>().ok().filter(|valor| *valor > 0)?;
    let sessao = sessao.parse::<i64>().ok().filter(|valor| *valor > 0)?;
    Some((conta, sessao))
}

/// Cria a sessão do login.
pub(super) async fn tratar_criar(requisicao: &str, trace: &str, acoes: &dyn Acoes) -> Resposta {
    let corpo = match CorpoSessao::de_json(obter_corpo(requisicao)) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_contrato(&erro, trace),
    };
    if let Err(erro) = corpo.validar() {
        return erro_contrato(&erro, trace);
    }
    match acoes.criar_sessao(&corpo).await {
        Ok(id) => Resposta::nova(201, json!({ "id": id }).to_string()),
        Err(erro) => erro_contrato(&erro, trace),
    }
}

/// Lê a sessão viva pelo hash do token.
pub(super) async fn tratar_ler(hash: &str, trace: &str, acoes: &dyn Acoes) -> Resposta {
    match acoes.ler_sessao(hash).await {
        Ok(Some(sessao)) => Resposta::nova(
            200,
            json!({
                "session": {
                    "id": sessao.id,
                    "person_id": sessao.person_id,
                    "email": sessao.email,
                    "role": sessao.papel,
                    "display_name": sessao.display_name,
                    "expires_at": sessao.expires_at,
                }
            })
            .to_string(),
        ),
        Ok(None) => erro_contrato(&ErroPessoa::Ausente, trace),
        Err(erro) => erro_contrato(&erro, trace),
    }
}

/// Revoga a sessão pelo hash do token.
pub(super) async fn tratar_revogar(hash: &str, trace: &str, acoes: &dyn Acoes) -> Resposta {
    match acoes.revogar_sessao(hash).await {
        Ok(revogada) => Resposta::nova(200, json!({ "revoked": revogada }).to_string()),
        Err(erro) => erro_contrato(&erro, trace),
    }
}

/// Lista as sessões vivas da pessoa.
pub(super) async fn tratar_listar(conta: i64, trace: &str, acoes: &dyn Acoes) -> Resposta {
    match acoes.listar_sessoes(conta).await {
        Ok(sessoes) => {
            let itens: Vec<_> = sessoes
                .into_iter()
                .map(|sessao| {
                    json!({
                        "id": sessao.id,
                        "created_at": sessao.created_at,
                        "last_seen_at": sessao.last_seen_at,
                        "expires_at": sessao.expires_at,
                        "user_agent": sessao.user_agent,
                    })
                })
                .collect();
            Resposta::nova(200, json!({ "sessions": itens }).to_string())
        }
        Err(erro) => erro_contrato(&erro, trace),
    }
}

/// Revoga uma sessão da pessoa.
pub(super) async fn tratar_revogar_da_pessoa(
    conta: i64,
    sessao: i64,
    trace: &str,
    acoes: &dyn Acoes,
) -> Resposta {
    match acoes.revogar_sessao_da_pessoa(conta, sessao).await {
        Ok(revogada) => Resposta::nova(200, json!({ "revoked": revogada }).to_string()),
        Err(erro) => erro_contrato(&erro, trace),
    }
}

/// Revoga todas as sessões vivas da pessoa.
pub(super) async fn tratar_revogar_todas(conta: i64, trace: &str, acoes: &dyn Acoes) -> Resposta {
    match acoes.revogar_todas_as_sessoes(conta).await {
        Ok(quantidade) => Resposta::nova(200, json!({ "revoked": quantidade }).to_string()),
        Err(erro) => erro_contrato(&erro, trace),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caminhos_do_contrato_sao_reconhecidos() {
        let hash = "a".repeat(64);
        assert!(eh_colecao("/portal-sessions"));
        assert!(!eh_colecao("/portal-sessions/"));
        assert_eq!(
            caminho_hash(&format!("/portal-sessions/{hash}")),
            Some(hash.clone())
        );
        assert_eq!(caminho_hash("/portal-sessions/curto"), None);
        assert_eq!(caminho_hash(&format!("/portal-sessions/{hash}/x")), None);
        assert_eq!(caminho_lista("/portal-persons/7/sessions"), Some(7));
        assert_eq!(caminho_lista("/portal-persons/0/sessions"), None);
        assert_eq!(caminho_lista("/portal-persons/7/sessions/1"), None);
        assert_eq!(
            caminho_sessao_da_pessoa("/portal-persons/7/sessions/33"),
            Some((7, 33))
        );
        assert_eq!(
            caminho_sessao_da_pessoa("/portal-persons/7/sessions/0"),
            None
        );
    }
}
