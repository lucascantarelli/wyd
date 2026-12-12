use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

/// Linha do pedido de entrega.
pub(crate) struct DeliveryRow {
    pub(crate) id: i64,
    pub(crate) kind: String,
    pub(crate) account_id: Option<i64>,
    pub(crate) character_id: Option<i64>,
    pub(crate) item_index: Option<i32>,
    pub(crate) qty: Option<i32>,
    pub(crate) gold_amount: Option<i64>,
    pub(crate) level_delta: Option<i32>,
}

/// Reivindica uma linha que ainda está `pending`.
pub(crate) async fn delivery_claim_by_key(
    conn: &mut PgConnection,
    delivery_id: i64,
) -> Result<bool, sqlx::Error> {
    let updated = sqlx::query(
        "UPDATE ops.delivery_queue\n            SET status = 'claimed', claimed_at = now()\n          WHERE id = $1 AND status = 'pending'\n      RETURNING id",
    )
    .bind(delivery_id)
    .execute(&mut *conn)
    .await?;
    Ok(updated.rows_affected() == 1)
}

/// Reserva a próxima linha `pending` em ordem de `id`, sem esperar por outra sessão.
pub(crate) async fn delivery_claim_next(
    conn: &mut PgConnection,
) -> Result<Option<DeliveryRow>, sqlx::Error> {
    let row = sqlx::query(
        "UPDATE ops.delivery_queue\n            SET status = 'claimed', claimed_at = now()\n          WHERE id = (SELECT id FROM ops.delivery_queue WHERE status = 'pending' ORDER BY id FOR UPDATE SKIP LOCKED LIMIT 1)\n      RETURNING id, kind, account_id, character_id, item_index, qty, gold_amount, level_delta",
    )
    .fetch_optional(&mut *conn)
    .await?;
    row.map(delivery_from_row).transpose()
}

fn delivery_from_row(line: PgRow) -> Result<DeliveryRow, sqlx::Error> {
    Ok(DeliveryRow {
        id: line.try_get("id")?,
        kind: line.try_get("kind")?,
        account_id: line.try_get("account_id")?,
        character_id: line.try_get("character_id")?,
        item_index: line.try_get("item_index")?,
        qty: line.try_get("qty")?,
        gold_amount: line.try_get("gold_amount")?,
        level_delta: line.try_get("level_delta")?,
    })
}

/// Fecha a linha como `applied`.
pub(crate) async fn delivery_mark_applied(
    conn: &mut PgConnection,
    delivery_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE ops.delivery_queue SET status = 'applied', closed_at = now() WHERE id = $1")
        .bind(delivery_id)
        .execute(&mut *conn)
        .await
        .map(|_| ())
}

/// Fecha a linha como `failed`, com motivo de 1–200 caracteres.
pub(crate) async fn delivery_mark_failed(
    conn: &mut PgConnection,
    delivery_id: i64,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE ops.delivery_queue SET status = 'failed', failure_reason = $2, closed_at = now() WHERE id = $1",
    )
    .bind(delivery_id)
    .bind(reason)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// Quantas linhas ainda aguardam dreno.
pub(crate) async fn delivery_pending_count(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM ops.delivery_queue WHERE status = 'pending'")
        .fetch_one(&mut *conn)
        .await
}
