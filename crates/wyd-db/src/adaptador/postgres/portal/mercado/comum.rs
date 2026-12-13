//! Peças comuns do mercado: taxa vigente, carteira, lançamento, notificação e reputação.
//!
//! As funções recebem a conexão da transação corrente (`&mut PgConnection`), para as operações de
//! mercado moverem carteira, lançamento e anúncio na mesma transação.

use super::super::erro::ErroPortalSql;
use sqlx::PgConnection;

pub(crate) const TAXA_PADRAO: i32 = 500;
pub(crate) const MAX_ANUNCIOS: i64 = 50;
pub(crate) const MAX_LANCES_MINUTO: i64 = 20;

fn sql(erro: sqlx::Error) -> ErroPortalSql {
    ErroPortalSql::de_sql(&erro)
}

/// Chave derivada de um passo interno (`compra`, `entrega`, `taxa`) a partir da chave do pedido.
///
/// `ops.idempotency_record.key` só aceita `[A-Za-z0-9_-]` com 16 a 64 caracteres em
/// `ck_idempotency_record_chave`; por isso o separador é `-` e a soma é truncada no limite.
pub(crate) fn derivada(chave: &str, sufixo: &str) -> String {
    let limite = 64usize.saturating_sub(sufixo.len() + 1);
    let base: String = chave.chars().take(limite).collect();
    format!("{base}-{sufixo}")
}

/// Taxa vigente em pontos-base; sem regra, a taxa padrão.
pub(crate) async fn taxa(conn: &mut PgConnection) -> Result<i32, ErroPortalSql> {
    let taxa: Option<i32> = sqlx::query_scalar(
        "SELECT fee_bps FROM portal.market_fee_rule
          WHERE effective_from <= now() ORDER BY effective_from DESC LIMIT 1",
    )
    .fetch_optional(&mut *conn)
    .await
    .map_err(sql)?;
    Ok(taxa.unwrap_or(TAXA_PADRAO))
}

/// Personagem pertence à conta e não está excluído.
pub(crate) async fn personagem_da_conta(
    conn: &mut PgConnection,
    character_id: i64,
    account_id: i64,
) -> Result<bool, ErroPortalSql> {
    let achou: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM portal.v_character
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(account_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(sql)?;
    Ok(achou.is_some())
}

/// Saldo atual da carteira, ou `None` quando ela ainda não existe.
pub(crate) async fn saldo(
    conn: &mut PgConnection,
    account_id: i64,
) -> Result<Option<i64>, ErroPortalSql> {
    sqlx::query_scalar("SELECT balance FROM portal.market_wallet WHERE account_id = $1")
        .bind(account_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(sql)
}

/// Lançamento na carteira: trava a linha, soma o valor e grava o ledger na mesma transação.
pub(crate) async fn mover(
    conn: &mut PgConnection,
    account_id: i64,
    amount: i64,
    kind: &str,
    chave: &str,
    ref_kind: &str,
    ref_id: i64,
) -> Result<i64, ErroPortalSql> {
    let atual: Option<i64> = sqlx::query_scalar(
        "SELECT balance FROM portal.market_wallet WHERE account_id = $1 FOR UPDATE",
    )
    .bind(account_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(sql)?;
    let atual = atual.unwrap_or(0);
    if atual == 0 {
        sqlx::query(
            "INSERT INTO portal.market_wallet (account_id) VALUES ($1) ON CONFLICT DO NOTHING",
        )
        .bind(account_id)
        .execute(&mut *conn)
        .await
        .map_err(sql)?;
    }
    let proximo = atual.checked_add(amount).ok_or(ErroPortalSql::Regra)?;
    if proximo < 0 {
        return Err(ErroPortalSql::Conflito);
    }
    sqlx::query(
        "UPDATE portal.market_wallet SET balance = $2, updated_at = now() WHERE account_id = $1",
    )
    .bind(account_id)
    .bind(proximo)
    .execute(&mut *conn)
    .await
    .map_err(sql)?;
    sqlx::query(
        "INSERT INTO portal.market_ledger
           (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(account_id)
    .bind(kind)
    .bind(amount)
    .bind(proximo)
    .bind(ref_kind)
    .bind(ref_id)
    .bind(chave)
    .execute(&mut *conn)
    .await
    .map_err(sql)?;
    Ok(proximo)
}

/// Lança a taxa na conta zero, o sumidouro do mercado.
pub(crate) async fn taxa_sumidouro(
    conn: &mut PgConnection,
    amount: i64,
    chave: &str,
    ref_id: i64,
) -> Result<(), ErroPortalSql> {
    if amount == 0 {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO portal.market_ledger
           (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key)
         VALUES (0, 'taxa', $1, 0, 'transacao', $2, $3)",
    )
    .bind(amount)
    .bind(ref_id)
    .bind(chave)
    .execute(&mut *conn)
    .await
    .map_err(sql)?;
    Ok(())
}

/// Grava a notificação do mercado uma vez só.
pub(crate) async fn notificar(
    conn: &mut PgConnection,
    account_id: i64,
    kind: &str,
    ref_kind: &str,
    ref_id: i64,
) -> Result<(), ErroPortalSql> {
    sqlx::query(
        "INSERT INTO portal.market_notification (account_id, kind, ref_kind, ref_id)
         SELECT $1, $2, $3, $4
          WHERE NOT EXISTS (
            SELECT 1 FROM portal.market_notification
             WHERE account_id = $1 AND kind = $2 AND ref_kind = $3 AND ref_id = $4
          )",
    )
    .bind(account_id)
    .bind(kind)
    .bind(ref_kind)
    .bind(ref_id)
    .execute(&mut *conn)
    .await
    .map_err(sql)?;
    Ok(())
}

/// Soma uma venda concluída ou uma venda disputada no placar da conta.
pub(crate) async fn reputacao(
    conn: &mut PgConnection,
    account_id: i64,
    disputada: bool,
) -> Result<(), ErroPortalSql> {
    let (concluidas, disputadas) = if disputada { (0, 1) } else { (1, 0) };
    sqlx::query(
        "INSERT INTO portal.market_reputation (account_id, sales_completed, sales_disputed)
         VALUES ($1, $2, $3)
         ON CONFLICT (account_id) DO UPDATE
           SET sales_completed = portal.market_reputation.sales_completed + $2,
               sales_disputed = portal.market_reputation.sales_disputed + $3,
               updated_at = now()",
    )
    .bind(account_id)
    .bind(concluidas)
    .bind(disputadas)
    .execute(&mut *conn)
    .await
    .map_err(sql)?;
    Ok(())
}

/// Chave de idempotência no mesmo formato que `ops.idempotency_record` exige.
pub(crate) fn chave_valida(chave: &str) -> bool {
    (16..=64).contains(&chave.len())
        && chave
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}
