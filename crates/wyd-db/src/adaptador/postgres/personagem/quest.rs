//! SQL de `game.character_quest` e dos itens alterados pela quest.

use sqlx::{PgConnection, Row};

/// Linha de `game.character_quest` travada para o CAS de etapa.
pub(crate) struct QuestRow {
    pub(crate) step: i16,
    pub(crate) progress: i32,
    pub(crate) completed: bool,
}

/// Trava a linha da quest do personagem, se existir.
pub(crate) async fn character_quest_lock(
    conn: &mut PgConnection,
    character_id: i64,
    quest_code: &str,
) -> Result<Option<QuestRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT step, progress, (completed_at IS NOT NULL) AS completed
           FROM game.character_quest
          WHERE character_id = $1 AND quest_code = $2
          FOR UPDATE",
    )
    .bind(character_id)
    .bind(quest_code)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|linha| {
            Ok(QuestRow {
                step: linha.try_get("step")?,
                progress: linha.try_get("progress")?,
                completed: linha.try_get("completed")?,
            })
        })
        .transpose()
}

/// Cria a linha de progresso da quest (`progress = 1`).
pub(crate) async fn character_quest_insert(
    conn: &mut PgConnection,
    character_id: i64,
    quest_code: &str,
    step: i16,
    completed: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_quest
                (character_id, quest_code, step, progress, completed_at)
         VALUES ($1, $2, $3, 1, CASE WHEN $4 THEN now() ELSE NULL END)",
    )
    .bind(character_id)
    .bind(quest_code)
    .bind(step)
    .bind(completed)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// Avança a etapa já travada com CAS de `step`, `progress` e conclusão nula.
pub(crate) async fn character_quest_update(
    conn: &mut PgConnection,
    character_id: i64,
    quest_code: &str,
    step_expected: i16,
    step_after: i16,
    completed: bool,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE game.character_quest
            SET step = $4,
                progress = 1,
                completed_at = CASE WHEN $5 THEN now() ELSE NULL END
          WHERE character_id = $1
            AND quest_code = $2
            AND step = $3
            AND progress = 1
            AND completed_at IS NULL",
    )
    .bind(character_id)
    .bind(quest_code)
    .bind(step_expected)
    .bind(step_after)
    .bind(completed)
    .execute(&mut *conn)
    .await
    .map(|r| r.rows_affected())
}
