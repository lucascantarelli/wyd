//! Sessão revogável do portal (`G3`) sobre o `wyd-db`.
//!
//! O SQL mora em `wyd_db::porta::sessao_portal`; este módulo só mede o prazo, traduz o erro e
//! devolve os tipos que a borda HTTP serializa.

use super::{Banco, PRAZO_TRANSACAO};
use crate::dominio::pessoa::sessao::{CorpoSessao, ErroPessoa};
use tokio::time::timeout;

/// Sessão viva lida para o portal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessaoLida {
    /// Identificador da linha de `portal.person_session`.
    pub id: i64,
    /// Pessoa dona da sessão.
    pub person_id: i64,
    /// E-mail da pessoa.
    pub email: String,
    /// Papel da pessoa.
    pub papel: String,
    /// Nome de exibição, quando o perfil existe.
    pub display_name: Option<String>,
    /// Validade em RFC 3339 UTC.
    pub expires_at: String,
}

/// Item da lista de sessões vivas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessaoListada {
    /// Identificador da sessão.
    pub id: i64,
    /// Instante de abertura em RFC 3339 UTC.
    pub created_at: String,
    /// Último sinal em RFC 3339 UTC.
    pub last_seen_at: String,
    /// Validade em RFC 3339 UTC.
    pub expires_at: String,
    /// Agente do navegador.
    pub user_agent: Option<String>,
}

impl Banco {
    /// Cria a sessão do login.
    pub async fn criar_sessao(&self, corpo: &CorpoSessao) -> Result<i64, ErroPessoa> {
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::sessao_portal::criar(
                self.pool().inner(),
                corpo.person_id,
                &corpo.token_hash,
                corpo.ip.as_deref(),
                corpo.agente(),
                &corpo.expires_at,
            ),
        )
        .await
        {
            Ok(Ok(id)) => Ok(id),
            Ok(Err(_)) | Err(_) => Err(ErroPessoa::Indisponivel),
        }
    }

    /// Lê a sessão viva pelo hash do token.
    pub async fn ler_sessao(&self, token_hash: &str) -> Result<Option<SessaoLida>, ErroPessoa> {
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::sessao_portal::ler(self.pool().inner(), token_hash),
        )
        .await
        {
            Ok(Ok(Some(sessao))) => Ok(Some(SessaoLida {
                id: sessao.id,
                person_id: sessao.person_id,
                email: sessao.email,
                papel: sessao.papel,
                display_name: sessao.display_name,
                expires_at: sessao.expires_at,
            })),
            Ok(Ok(None)) => Ok(None),
            Ok(Err(_)) | Err(_) => Err(ErroPessoa::Indisponivel),
        }
    }

    /// Revoga a sessão pelo hash do token.
    pub async fn revogar_sessao(&self, token_hash: &str) -> Result<bool, ErroPessoa> {
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::sessao_portal::revogar_hash(self.pool().inner(), token_hash),
        )
        .await
        {
            Ok(Ok(revogada)) => Ok(revogada),
            Ok(Err(_)) | Err(_) => Err(ErroPessoa::Indisponivel),
        }
    }

    /// Lista as sessões vivas da pessoa.
    pub async fn listar_sessoes(&self, person_id: i64) -> Result<Vec<SessaoListada>, ErroPessoa> {
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::sessao_portal::listar(self.pool().inner(), person_id),
        )
        .await
        {
            Ok(Ok(sessoes)) => Ok(sessoes
                .into_iter()
                .map(|sessao| SessaoListada {
                    id: sessao.id,
                    created_at: sessao.created_at,
                    last_seen_at: sessao.last_seen_at,
                    expires_at: sessao.expires_at,
                    user_agent: sessao.user_agent,
                })
                .collect()),
            Ok(Err(_)) | Err(_) => Err(ErroPessoa::Indisponivel),
        }
    }

    /// Revoga uma sessão da pessoa.
    pub async fn revogar_sessao_da_pessoa(
        &self,
        person_id: i64,
        sessao_id: i64,
    ) -> Result<bool, ErroPessoa> {
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::sessao_portal::revogar(self.pool().inner(), person_id, sessao_id),
        )
        .await
        {
            Ok(Ok(revogada)) => Ok(revogada),
            Ok(Err(_)) | Err(_) => Err(ErroPessoa::Indisponivel),
        }
    }

    /// Revoga todas as sessões vivas da pessoa.
    pub async fn revogar_todas_as_sessoes(&self, person_id: i64) -> Result<u64, ErroPessoa> {
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::sessao_portal::revogar_todas(self.pool().inner(), person_id),
        )
        .await
        {
            Ok(Ok(quantidade)) => Ok(quantidade),
            Ok(Err(_)) | Err(_) => Err(ErroPessoa::Indisponivel),
        }
    }
}
