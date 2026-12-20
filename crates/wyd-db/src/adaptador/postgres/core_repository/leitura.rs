//! Leituras independentes de sessão e personagem da porta C4.

use super::erros::map_erro_sql;
use super::mapeamento::{character_para_snapshot, i64_de_u64, sem_sinal, sessao_para_snapshot};
use super::{AtributosDeChatBanco, CanalBanco};
use crate::adaptador::postgres::{conta, personagem, sessao};
use sqlx::{PgPool, Row};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, SessionSnapshot};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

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

/// Lê a configuração do canal e a presença viva no grupo/canal.
pub(super) async fn canal_do_grupo(
    pool: &PgPool,
    group_id: i16,
    channel: i16,
) -> Result<Option<CanalBanco>, StoreError> {
    let row = sqlx::query(
        "SELECT sc.enabled, sc.max_players, sc.maintenance, sc.role,\n                (SELECT count(*)::bigint\n                   FROM game.session s\n                  WHERE s.group_id = sc.group_id\n                    AND s.channel = sc.channel\n                    AND s.released_at IS NULL) AS sessoes_vivas\n           FROM game.server_channel sc\n          WHERE sc.group_id = $1 AND sc.channel = $2 AND sc.channel > 0",
    )
    .bind(group_id)
    .bind(channel)
    .fetch_optional(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let Some(linha) = row else {
        return Ok(None);
    };
    let enabled: bool = linha.try_get("enabled").map_err(|e| map_erro_sql(&e))?;
    let max_players: Option<i32> = linha.try_get("max_players").map_err(|e| map_erro_sql(&e))?;
    let maintenance: bool = linha.try_get("maintenance").map_err(|e| map_erro_sql(&e))?;
    let role: Option<String> = linha.try_get("role").map_err(|e| map_erro_sql(&e))?;
    let sessoes_vivas: i64 = linha
        .try_get("sessoes_vivas")
        .map_err(|e| map_erro_sql(&e))?;
    Ok(Some(CanalBanco {
        enabled,
        max_players: max_players
            .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?,
        maintenance,
        role: role.ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?,
        sessoes_vivas,
    }))
}

/// Lê staff e guilda do personagem para o roteamento de chat.
pub(super) async fn atributos_de_chat(
    pool: &PgPool,
    character_id: CharacterId,
    account_id: AccountId,
) -> Result<Option<AtributosDeChatBanco>, StoreError> {
    let (Some(cid), Some(aid)) = (i64_de_u64(character_id.get()), i64_de_u64(account_id.get()))
    else {
        return Ok(None);
    };
    let row = sqlx::query(
        "SELECT (a.role IN ('moderator', 'admin')) AS staff,\n                gm.guild_id\n           FROM game.character c\n           JOIN game.account a ON a.id = c.account_id\n           LEFT JOIN game.guild_member gm ON gm.character_id = c.id\n          WHERE c.id = $1 AND c.account_id = $2 AND c.deleted_at IS NULL",
    )
    .bind(cid)
    .bind(aid)
    .fetch_optional(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let Some(linha) = row else {
        return Ok(None);
    };
    let staff: bool = linha.try_get("staff").map_err(|e| map_erro_sql(&e))?;
    let guilda: Option<i64> = linha.try_get("guild_id").map_err(|e| map_erro_sql(&e))?;
    Ok(Some(AtributosDeChatBanco { staff, guilda }))
}

/// Lista os personagens vivos da conta para a tela de seleção do CPSock.
pub(super) async fn listar_personagens(
    pool: &PgPool,
    account_id: AccountId,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    let Some(aid) = i64_de_u64(account_id.get()) else {
        return Ok(Vec::new());
    };
    let mut conn = pool.acquire().await.map_err(|e| map_erro_sql(&e))?;
    personagem::personagens_por_conta(&mut conn, aid)
        .await
        .map_err(|e| map_erro_sql(&e))
}
