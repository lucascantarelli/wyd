use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

/// Linha de `game.session` lida para o snapshot.
pub(crate) struct SessionRow {
    pub(crate) id: i64,
    pub(crate) account_id: i64,
    pub(crate) character_id: Option<i64>,
    pub(crate) group_id: i16,
    pub(crate) channel: i16,
    pub(crate) client_version: i32,
    pub(crate) opened_at_millis: i64,
    pub(crate) released_at_millis: Option<i64>,
    pub(crate) released_reason: Option<String>,
}

/// Lê a sessão pelo identificador.
pub(crate) async fn session_load(
    conn: &mut PgConnection,
    session_id: i64,
) -> Result<Option<SessionRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT id, account_id, character_id, group_id, channel, client_version,\n                (extract(epoch FROM opened_at) * 1000)::bigint AS opened_at_millis,\n                (extract(epoch FROM released_at) * 1000)::bigint AS released_at_millis,\n                released_reason\n           FROM game.session\n          WHERE id = $1",
    )
    .bind(session_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            Ok(SessionRow {
                id: line.try_get("id")?,
                account_id: line.try_get("account_id")?,
                character_id: line.try_get("character_id")?,
                group_id: line.try_get("group_id")?,
                channel: line.try_get("channel")?,
                client_version: line.try_get("client_version")?,
                opened_at_millis: line.try_get("opened_at_millis")?,
                released_at_millis: line.try_get("released_at_millis")?,
                released_reason: line.try_get("released_reason")?,
            })
        })
        .transpose()
}
