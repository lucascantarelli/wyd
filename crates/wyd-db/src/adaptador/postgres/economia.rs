use sqlx::{PgConnection, Row};

/// Destino do efeito de ouro.
pub(crate) struct AccountDestination {
    pub(crate) active: bool,
    pub(crate) blocked: bool,
}

/// Primeiro slot livre da mochila (0–79), ou `None` quando os 80 estão ocupados.
pub(crate) async fn free_item_slot(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<i16>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT s::smallint
           FROM generate_series(0, 79) AS s
          WHERE NOT EXISTS (
                SELECT 1 FROM game.character_item i
                 WHERE i.character_id = $1 AND i.slot = s
          )
          ORDER BY s
          LIMIT 1",
    )
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Primeiro slot livre da mochila no intervalo `[inicio, fim]`, ou `None` quando todos
/// estão ocupados.
pub(crate) async fn free_backpack_slot(
    conn: &mut PgConnection,
    character_id: i64,
    inicio: i32,
    fim: i32,
) -> Result<Option<i16>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT s::smallint
           FROM generate_series($2::integer, $3::integer) AS s
          WHERE NOT EXISTS (
                SELECT 1 FROM game.character_item i
                 WHERE i.character_id = $1 AND i.slot = s
          )
          ORDER BY s
          LIMIT 1",
    )
    .bind(character_id)
    .bind(inicio)
    .bind(fim)
    .fetch_optional(&mut *conn)
    .await
}

/// Estado e bloqueio da conta de destino.
pub(crate) async fn account_destination(
    conn: &mut PgConnection,
    account_id: i64,
) -> Result<Option<AccountDestination>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT a.status, COALESCE(m.blocked, false) AS blocked
           FROM game.account a
           LEFT JOIN game.account_moderation m ON m.account_id = a.id
          WHERE a.id = $1",
    )
    .bind(account_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            let status: String = line.try_get("status")?;
            Ok(AccountDestination {
                active: status == "active",
                blocked: line.try_get("blocked")?,
            })
        })
        .transpose()
}

/// Credita a carteira, criando a linha que faltar; `None` quando o teto de 32 bits seria passado.
pub(crate) async fn wallet_credit(
    conn: &mut PgConnection,
    account_id: i64,
    amount: i64,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO game.account_wallet (account_id, coin)\n         VALUES ($1, $2)\n         ON CONFLICT (account_id) DO UPDATE\n            SET coin = game.account_wallet.coin + EXCLUDED.coin\n          WHERE game.account_wallet.coin + EXCLUDED.coin <= 2147483647\n         RETURNING coin",
    )
    .bind(account_id)
    .bind(amount)
    .fetch_optional(&mut *conn)
    .await
}

/// Acrescenta a linha de histórico da carteira.
pub(crate) async fn ledger_append(
    conn: &mut PgConnection,
    account_id: i64,
    delta: i64,
    balance_after: i64,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.account_ledger (account_id, delta, balance_after, reason)\n         VALUES ($1, $2, $3, $4)",
    )
    .bind(account_id)
    .bind(delta)
    .bind(balance_after)
    .bind(reason)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}
