//! Leituras independentes de sessão e personagem da porta C4.

use super::erros::map_erro_sql;
use super::mapeamento::{character_para_snapshot, i64_de_u64, sem_sinal, sessao_para_snapshot};
use crate::adaptador::postgres::{conta, personagem, sessao};
use sqlx::PgPool;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

/// Resolve a conta ativa pelo login normalizado; login vazio é ausência.
pub(super) async fn conta_por_login(
    pool: &PgPool,
    login: &str,
) -> Result<Option<AccountId>, StoreError> {
    let login = login.trim();
    if login.is_empty() {
        return Ok(None);
    }
    let Some(id) = conta::id_ativo_por_login(pool, login)
        .await
        .map_err(|e| map_erro_sql(&e))?
    else {
        return Ok(None);
    };
    Ok(Some(AccountId::novo(sem_sinal(id)?)))
}

/// Lê a sessão; id fora do `BIGINT` do banco é ausência, não erro.
pub(super) async fn load_session(
    pool: &PgPool,
    session_id: SessionId,
) -> Result<Option<SessionSnapshot>, StoreError> {
    let Some(id) = i64_de_u64(session_id.get()) else {
        return Ok(None);
    };
    let mut conn = pool.acquire().await.map_err(|e| map_erro_sql(&e))?;
    let row = sessao::session_load(&mut conn, id)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    row.map(sessao_para_snapshot).transpose()
}

/// Lê o personagem escopado à conta; outra conta ou excluído é ausência.
pub(super) async fn load_character(
    pool: &PgPool,
    character_id: CharacterId,
    account_id: AccountId,
) -> Result<Option<CharacterSnapshot>, StoreError> {
    let (Some(cid), Some(aid)) = (i64_de_u64(character_id.get()), i64_de_u64(account_id.get()))
    else {
        return Ok(None);
    };
    let mut conn = pool.acquire().await.map_err(|e| map_erro_sql(&e))?;
    let row = personagem::character_load(&mut conn, cid, aid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    row.map(character_para_snapshot).transpose()
}

/// Lista os personagens vivos da conta para a tela de seleção do CPSock.
pub(super) async fn listar_personagens(
    pool: &PgPool,
    account_id: AccountId,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    let Some(aid) = i64_de_u64(account_id.get()) else {
        return Ok(Vec::new());
    };
    personagem::personagens_por_conta(pool, aid)
        .await
        .map_err(|e| map_erro_sql(&e))
}
