//! SQL do agregado `conta` (provisionamento de conta de jogo).

use sqlx::{PgPool, Postgres, Transaction};

/// Resolve o id de uma conta ativa pelo login normalizado.
pub async fn id_ativo_por_login(pool: &PgPool, login: &str) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM game.account\n          WHERE login_fold = lower(btrim($1)) AND status = 'active'",
    )
    .bind(login)
    .fetch_optional(pool)
    .await
}

/// Lê login canônico e hash da senha de uma conta ativa pelo login normalizado.
pub async fn credencial_ativa(
    pool: &PgPool,
    login: &str,
) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT login, password_hash FROM game.account\n          WHERE login_fold = lower(btrim($1)) AND status = 'active'",
    )
    .bind(login)
    .fetch_optional(pool)
    .await
}

/// Conta contas ativas visíveis ao login.
pub async fn total_ativas(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM game.account WHERE status = 'active'")
        .fetch_one(pool)
        .await
}

/// Serializa a criação por pessoa.
pub async fn travar_por_pessoa(
    tx: &mut Transaction<'_, Postgres>,
    person_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("game-account:{person_id}"))
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Confere o teto de contas e escolhe a primeira vaga livre da pessoa.
pub async fn vaga_livre(
    tx: &mut Transaction<'_, Postgres>,
    person_id: i64,
    max_contas: i64,
) -> Result<i16, sqlx::Error> {
    let usadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM game.account WHERE person_id = $1 AND status <> 'closed'",
    )
    .bind(person_id)
    .fetch_one(&mut **tx)
    .await?;
    if usadas >= max_contas {
        return Err(sqlx::Error::RowNotFound);
    }
    let ocupadas: Vec<i16> = sqlx::query_scalar(
        "SELECT slot FROM game.account WHERE person_id = $1 AND status <> 'closed'",
    )
    .bind(person_id)
    .fetch_all(&mut **tx)
    .await?;
    (1..=max_contas as i16)
        .find(|vaga| !ocupadas.contains(vaga))
        .ok_or(sqlx::Error::RowNotFound)
}

/// Insere a conta e devolve o id; violação de login único vira erro de constraint.
pub async fn inserir_conta(
    tx: &mut Transaction<'_, Postgres>,
    person_id: i64,
    slot: i16,
    login: &str,
    password_hash: &str,
    pin_hash: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query("SAVEPOINT provisionar_conta")
        .execute(&mut **tx)
        .await?;
    let inserida = sqlx::query_scalar::<_, i64>(
        r#"
        INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id
        "#,
    )
    .bind(person_id)
    .bind(slot)
    .bind(login)
    .bind(password_hash)
    .bind(pin_hash)
    .fetch_one(&mut **tx)
    .await;
    match inserida {
        Ok(id) => {
            sqlx::query("RELEASE SAVEPOINT provisionar_conta")
                .execute(&mut **tx)
                .await?;
            Ok(id)
        }
        Err(erro) => {
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT provisionar_conta")
                .execute(&mut **tx)
                .await;
            Err(erro)
        }
    }
}

/// Abre a carteira zerada da conta nova.
pub async fn abrir_carteira(
    tx: &mut Transaction<'_, Postgres>,
    account_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)")
        .bind(account_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Registra a criação na auditoria e devolve o audit_id.
pub async fn auditar_conta(
    tx: &mut Transaction<'_, Postgres>,
    person_id: i64,
    id: i64,
    slot: i16,
    login: &str,
    trace_id: &str,
) -> Result<i64, sqlx::Error> {
    let detalhe = serde_json::json!({
        "login": login,
        "slot": slot,
        "trace_id": trace_id,
    })
    .to_string();
    sqlx::query_scalar::<_, i64>(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('person', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(person_id)
    .bind("admin.account.create")
    .bind(format!("account:{id}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
}

use serde_json;
