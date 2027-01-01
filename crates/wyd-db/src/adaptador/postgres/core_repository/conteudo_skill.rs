//! Leitura fail-closed dos requisitos de skill do `ApplyBonus` tipo 2 e
//! sincronização do `skill_bonus` derivado.
//!
//! Fonte decidida pelo dono: `content.item_catalog` (`item_index = Detail`,
//! 5000..5095) para `req_*` e `content.skill_catalog` (`skill_index = Detail -
//! 5000`) para `skill_point`. Linha ausente ou desabilitada devolve `None`; o
//! domínio recusa sem assumir zero.

use super::erros::map_erro_sql;
use sqlx::{PgPool, Row};
use wyd_core::modelo::id::CharacterId;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

/// Linha combinada de `content.item_catalog` e `content.skill_catalog`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosSkillMasterBanco {
    /// `content.skill_catalog.skill_index` (`Detail - 5000`).
    pub skill_index: i16,
    /// `content.skill_catalog.skill_point`.
    pub skill_point: i16,
    /// `content.item_catalog.req_level`.
    pub req_level: i16,
    /// `content.item_catalog.req_str`.
    pub req_str: i16,
    /// `content.item_catalog.req_int`.
    pub req_int: i16,
    /// `content.item_catalog.req_dex`.
    pub req_dex: i16,
    /// `content.item_catalog.req_con`.
    pub req_con: i16,
}

/// Lê os requisitos habilitados do `Detail`; fora de 5000..5095 ou ausente é `None`.
pub(super) async fn dados_de_skill_master(
    pool: &PgPool,
    detail: i16,
) -> Result<Option<DadosSkillMasterBanco>, StoreError> {
    if !(5000..=5095).contains(&detail) {
        return Ok(None);
    }
    let linha = sqlx::query(
        "SELECT s.skill_index, s.skill_point,
                i.req_level, i.req_str, i.req_int, i.req_dex, i.req_con
           FROM content.item_catalog i
           JOIN content.skill_catalog s ON s.skill_index = i.item_index - 5000
          WHERE i.item_index = $1 AND i.enabled AND s.enabled",
    )
    .bind(i32::from(detail))
    .fetch_optional(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let Some(linha) = linha else {
        return Ok(None);
    };
    let campo = |nome: &str| linha.try_get::<i16, _>(nome).map_err(|e| map_erro_sql(&e));
    Ok(Some(DadosSkillMasterBanco {
        skill_index: campo("skill_index")?,
        skill_point: campo("skill_point")?,
        req_level: campo("req_level")?,
        req_str: campo("req_str")?,
        req_int: campo("req_int")?,
        req_dex: campo("req_dex")?,
        req_con: campo("req_con")?,
    }))
}

/// Soma o custo das skills aprendidas do personagem em `game.character_skill`.
///
/// Devolve `None` quando alguma linha aprendida não tem catálogo em
/// `content.skill_catalog`; o chamador preserva o `skill_bonus` persistido.
pub(super) async fn custo_de_skills_aprendidas(
    pool: &PgPool,
    character_id: CharacterId,
) -> Result<Option<i32>, StoreError> {
    let id = character_id_i64(character_id)?;
    let linha = sqlx::query(
        "SELECT COUNT(cs.skill_index)::bigint AS total,\n                COUNT(s.skill_index)::bigint AS catalogadas,\n                COALESCE(SUM(s.skill_point), 0)::bigint AS custo\n           FROM game.character_skill cs\n           LEFT JOIN content.skill_catalog s ON s.skill_index = cs.skill_index\n          WHERE cs.character_id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let total: i64 = linha.try_get("total").map_err(|e| map_erro_sql(&e))?;
    let catalogadas: i64 = linha.try_get("catalogadas").map_err(|e| map_erro_sql(&e))?;
    if total != catalogadas {
        return Ok(None);
    }
    let custo: i64 = linha.try_get("custo").map_err(|e| map_erro_sql(&e))?;
    i32::try_from(custo)
        .map(Some)
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))
}

/// Sincroniza `game.character.skill_bonus` com o derivado na leitura.
///
/// O `UPDATE` é condicional ao valor lido: se outra escrita concorrente já
/// mudou o campo, devolve `VersionConflict` sem sobrescrever.
pub(super) async fn sincronizar_skill_bonus(
    pool: &PgPool,
    character_id: CharacterId,
    esperado: i32,
    derivado: i32,
) -> Result<(), StoreError> {
    let id = character_id_i64(character_id)?;
    let linhas = sqlx::query(
        "UPDATE game.character
            SET skill_bonus = $3, version = version + 1
          WHERE id = $1 AND skill_bonus = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(esperado)
    .bind(derivado)
    .execute(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?
    .rows_affected();
    if linhas != 1 {
        return Err(StoreError::VersionConflict);
    }
    Ok(())
}

fn character_id_i64(character_id: CharacterId) -> Result<i64, StoreError> {
    i64::try_from(character_id.get())
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))
}
