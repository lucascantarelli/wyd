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

/// Linha de `game.server_channel` travada para admissão de sessão.
pub(crate) struct ChannelRuleRow {
    pub(crate) enabled: bool,
    pub(crate) max_players: Option<i32>,
    pub(crate) maintenance: Option<bool>,
    pub(crate) role: Option<String>,
}

/// Estado mínimo da sessão travada para as operações da UoW.
pub(crate) struct SessionLockRow {
    pub(crate) account_id: i64,
    pub(crate) character_id: Option<i64>,
    pub(crate) released: bool,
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

/// Trava a sessão e devolve o estado necessário à seleção ou à liberação.
pub(crate) async fn session_lock(
    conn: &mut PgConnection,
    session_id: i64,
) -> Result<Option<SessionLockRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT account_id, character_id,\n                released_at IS NOT NULL AS released, released_reason\n           FROM game.session\n          WHERE id = $1\n          FOR UPDATE",
    )
    .bind(session_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            Ok(SessionLockRow {
                account_id: line.try_get("account_id")?,
                character_id: line.try_get("character_id")?,
                released: line.try_get("released")?,
                released_reason: line.try_get("released_reason")?,
            })
        })
        .transpose()
}

/// Trava a linha do canal para serializar a checagem de capacidade.
pub(crate) async fn channel_lock(
    conn: &mut PgConnection,
    group_id: i16,
    channel: i16,
) -> Result<Option<ChannelRuleRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT enabled, max_players, maintenance, role\n           FROM game.server_channel\n          WHERE group_id = $1 AND channel = $2 AND channel > 0\n          FOR UPDATE",
    )
    .bind(group_id)
    .bind(channel)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            Ok(ChannelRuleRow {
                enabled: line.try_get("enabled")?,
                max_players: line.try_get("max_players")?,
                maintenance: line.try_get("maintenance")?,
                role: line.try_get("role")?,
            })
        })
        .transpose()
}

/// Conta as sessões vivas do grupo e canal no instante da transação.
pub(crate) async fn channel_live_sessions(
    conn: &mut PgConnection,
    group_id: i16,
    channel: i16,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)::bigint\n           FROM game.session\n          WHERE group_id = $1 AND channel = $2 AND released_at IS NULL",
    )
    .bind(group_id)
    .bind(channel)
    .fetch_one(&mut *conn)
    .await
}

/// Abre uma sessão viva com personagem nulo e devolve o identificador gerado.
pub(crate) async fn session_open(
    conn: &mut PgConnection,
    account_id: i64,
    group_id: i16,
    channel: i16,
    client_version: i32,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO game.session (account_id, group_id, channel, client_version)\n         VALUES ($1, $2, $3, $4)\n      RETURNING id",
    )
    .bind(account_id)
    .bind(group_id)
    .bind(channel)
    .bind(client_version)
    .fetch_one(&mut *conn)
    .await
}

/// Grava `character_id` somente na sessão viva, sem personagem e da conta.
pub(crate) async fn session_select_character(
    conn: &mut PgConnection,
    session_id: i64,
    account_id: i64,
    character_id: i64,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE game.session\n            SET character_id = $3\n          WHERE id = $1\n            AND account_id = $2\n            AND released_at IS NULL\n            AND character_id IS NULL\n      RETURNING id",
    )
    .bind(session_id)
    .bind(account_id)
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Libera a sessão viva uma vez com o motivo informado.
pub(crate) async fn session_release(
    conn: &mut PgConnection,
    session_id: i64,
    released_reason: &str,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE game.session\n            SET released_at = now(), released_reason = $2\n          WHERE id = $1\n            AND released_at IS NULL\n      RETURNING id",
    )
    .bind(session_id)
    .bind(released_reason)
    .fetch_optional(&mut *conn)
    .await
}
