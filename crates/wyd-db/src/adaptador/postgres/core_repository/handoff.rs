//! Consumo durável do handoff de troca de canal dentro da transação da UoW.

use super::erros::map_erro_sql;
use sqlx::PgConnection;
use wyd_core::porta::core_repository::StoreError;

/// Marca o digest do token como consumido na conexão da transação; `false`
/// quando já existe.
///
/// A limpeza das linhas expiradas há mais de um dia e a inserção do consumo
/// vão na mesma instrução SQL, em uma única ida ao banco. A transação da UoW
/// desfaz o consumo se a abertura da sessão falhar depois.
pub(super) async fn consumir(
    conn: &mut PgConnection,
    digest: [u8; 32],
    group_id: i16,
    channel: i16,
    expires_at: i64,
) -> Result<bool, StoreError> {
    let inserido = sqlx::query(
        "WITH limpeza AS (
             DELETE FROM game.channel_handoff
              WHERE expires_at < EXTRACT(EPOCH FROM now())::bigint - 86400
         )
         INSERT INTO game.channel_handoff (token_digest, group_id, channel, expires_at)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (token_digest) DO NOTHING",
    )
    .bind(digest.as_slice())
    .bind(group_id)
    .bind(channel)
    .bind(expires_at)
    .execute(&mut *conn)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    Ok(inserido.rows_affected() == 1)
}
