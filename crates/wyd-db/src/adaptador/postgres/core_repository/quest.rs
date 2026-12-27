//! Leitura do estado da quest (`game.character` + `game.character_quest`).

use super::erros::map_erro_sql;
use sqlx::{PgPool, Row};
use wyd_core::modelo::id::CharacterId;
use wyd_core::modelo::quest::QUEST_CAMPO_DE_TREINAMENTO;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

/// Estado da quest lido do banco para decisão no servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstadoQuestBanco {
    /// `game.character.tier`.
    pub tier: String,
    /// `step` da linha da quest (`0` quando não há linha).
    pub etapas: i16,
    /// `progress` da linha da quest (`0` quando não há linha).
    pub progresso: i32,
    /// `completed_at IS NOT NULL`.
    pub concluida: bool,
}

/// Lê o tier do personagem e o progresso da quest do Campo de Treinamento.
pub(super) async fn estado_da_quest(
    pool: &PgPool,
    character_id: CharacterId,
) -> Result<Option<EstadoQuestBanco>, StoreError> {
    let cid = i64::try_from(character_id.get())
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
    let linha = sqlx::query(
        "SELECT c.tier, q.step, q.progress, (q.completed_at IS NOT NULL) AS completed
           FROM game.character c
           LEFT JOIN game.character_quest q
             ON q.character_id = c.id AND q.quest_code = $2
          WHERE c.id = $1 AND c.deleted_at IS NULL",
    )
    .bind(cid)
    .bind(QUEST_CAMPO_DE_TREINAMENTO)
    .fetch_optional(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let Some(linha) = linha else {
        return Ok(None);
    };
    let step: Option<i16> = linha.try_get("step").map_err(|e| map_erro_sql(&e))?;
    let progress: Option<i32> = linha.try_get("progress").map_err(|e| map_erro_sql(&e))?;
    let completed: Option<bool> = linha.try_get("completed").map_err(|e| map_erro_sql(&e))?;
    Ok(Some(EstadoQuestBanco {
        tier: linha.try_get("tier").map_err(|e| map_erro_sql(&e))?,
        etapas: step.unwrap_or(0),
        progresso: progress.unwrap_or(0),
        concluida: completed.unwrap_or(false),
    }))
}
