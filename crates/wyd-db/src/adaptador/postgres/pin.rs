//! SQL do PIN de `game.account`: cadastro, conferência, bloqueio e auditoria.
//!
//! O chamador entrega os candidatos já normalizados pelo domínio; o último é o PIN novo usado só
//! no primeiro cadastro. A verificação do hash existente, a geração do Argon2id só no primeiro
//! cadastro e a política de tentativas ficam aqui, em uma transação com `SELECT ... FOR UPDATE` na
//! conta. Cadastro, troca e disparo do bloqueio gravam `ops.audit_log` na mesma transação, sem PIN
//! nem hash no detalhe.

use argon2::password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};

const ACAO_CADASTRO: &str = "account.pin.register";
const ACAO_TROCA: &str = "account.pin.change";
const ACAO_BLOQUEIO: &str = "account.pin.lockout";

/// Resultado de uma operação de PIN no PostgreSQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoPinBanco {
    /// O PIN informado confere com o hash cadastrado.
    Conferido,
    /// Primeira entrada: o PIN informado foi cadastrado.
    Cadastrado,
    /// O PIN novo substituiu o hash anterior.
    Alterado,
    /// PIN incorreto ou conta ativa ausente.
    Incorreto,
    /// Conta bloqueada por excesso de tentativas.
    Bloqueado,
}

/// Lê se a conta ativa tem PIN configurado; conta ausente devolve `None`.
pub(crate) async fn configurado(pool: &PgPool, login: &str) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT pin_hash IS NOT NULL FROM game.account
          WHERE login_fold = lower(btrim($1)) AND status = 'active'",
    )
    .bind(login)
    .fetch_optional(pool)
    .await
}

/// Confere o PIN existente ou cadastra o primeiro, aplicando falhas e bloqueio na mesma transação.
///
/// O hash Argon2id do último candidato (PIN novo) só é gerado quando `pin_hash` ainda é nulo; contas
/// com PIN cadastrado apenas verificam o hash existente.
pub(crate) async fn conferir(
    pool: &PgPool,
    login: &str,
    candidatos: &[String],
    max_falhas: i16,
    bloqueio_segundos: i64,
) -> Result<ResultadoPinBanco, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let Some((conta_id, login_canonico)) = travar_conta(&mut tx, login).await? else {
        return Ok(ResultadoPinBanco::Incorreto);
    };
    let (pin_hash, falhas_gravadas, bloqueado, tem_bloqueio): (Option<String>, i16, bool, bool) =
        sqlx::query_as(
            "SELECT pin_hash, pin_failure_count,
                    COALESCE(pin_locked_until > now(), false),
                    (pin_locked_until IS NOT NULL)
               FROM game.account WHERE id = $1",
        )
        .bind(conta_id)
        .fetch_one(&mut *tx)
        .await?;
    if bloqueado {
        return Ok(ResultadoPinBanco::Bloqueado);
    }
    let Some(hash) = pin_hash.as_deref() else {
        let Some(novo) = candidatos.last() else {
            return Ok(ResultadoPinBanco::Incorreto);
        };
        let Some(novo_hash) = hash_de_pin(novo) else {
            return Ok(ResultadoPinBanco::Incorreto);
        };
        sqlx::query(
            "UPDATE game.account
                SET pin_hash = $2, pin_failure_count = 0, pin_locked_until = NULL, updated_at = now()
              WHERE id = $1",
        )
        .bind(conta_id)
        .bind(&novo_hash)
        .execute(&mut *tx)
        .await?;
        let detalhe = json!({"login": login_canonico}).to_string();
        auditar(&mut tx, conta_id, ACAO_CADASTRO, &detalhe).await?;
        tx.commit().await?;
        return Ok(ResultadoPinBanco::Cadastrado);
    };
    let Some(parsed) = PasswordHash::new(hash).ok() else {
        return Ok(ResultadoPinBanco::Incorreto);
    };
    let confere = candidatos.iter().any(|candidato| {
        Argon2::default()
            .verify_password(candidato.as_bytes(), &parsed)
            .is_ok()
    });
    if confere {
        if falhas_gravadas != 0 || tem_bloqueio {
            sqlx::query(
                "UPDATE game.account
                    SET pin_failure_count = 0, pin_locked_until = NULL, updated_at = now()
                  WHERE id = $1",
            )
            .bind(conta_id)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        return Ok(ResultadoPinBanco::Conferido);
    }
    let falhas = if tem_bloqueio {
        0
    } else {
        falhas_gravadas.max(0)
    };
    let novas = falhas.saturating_add(1);
    if novas >= max_falhas {
        sqlx::query(
            "UPDATE game.account
                SET pin_failure_count = $2,
                    pin_locked_until = now() + make_interval(secs => $3),
                    updated_at = now()
              WHERE id = $1",
        )
        .bind(conta_id)
        .bind(novas)
        .bind(bloqueio_segundos as f64)
        .execute(&mut *tx)
        .await?;
        let detalhe = json!({
            "login": login_canonico,
            "failure_count": novas,
            "lock_seconds": bloqueio_segundos,
        })
        .to_string();
        auditar(&mut tx, conta_id, ACAO_BLOQUEIO, &detalhe).await?;
        tx.commit().await?;
        return Ok(ResultadoPinBanco::Bloqueado);
    }
    sqlx::query(
        "UPDATE game.account
            SET pin_failure_count = $2, pin_locked_until = NULL, updated_at = now()
          WHERE id = $1",
    )
    .bind(conta_id)
    .bind(novas)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ResultadoPinBanco::Incorreto)
}

/// Grava o PIN novo e zera falhas/bloqueio; chamado só depois da conferência na conexão.
pub(crate) async fn alterar(
    pool: &PgPool,
    login: &str,
    novo_hash: &str,
) -> Result<ResultadoPinBanco, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let Some((conta_id, login_canonico)) = travar_conta(&mut tx, login).await? else {
        return Ok(ResultadoPinBanco::Incorreto);
    };
    sqlx::query(
        "UPDATE game.account
            SET pin_hash = $2, pin_failure_count = 0, pin_locked_until = NULL, updated_at = now()
          WHERE id = $1",
    )
    .bind(conta_id)
    .bind(novo_hash)
    .execute(&mut *tx)
    .await?;
    let detalhe = json!({"login": login_canonico}).to_string();
    auditar(&mut tx, conta_id, ACAO_TROCA, &detalhe).await?;
    tx.commit().await?;
    Ok(ResultadoPinBanco::Alterado)
}

fn hash_de_pin(digitos: &str) -> Option<String> {
    Argon2::default()
        .hash_password(digitos.as_bytes())
        .ok()
        .map(|hash| hash.to_string())
}

async fn travar_conta(
    tx: &mut Transaction<'_, Postgres>,
    login: &str,
) -> Result<Option<(i64, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, login FROM game.account
          WHERE login_fold = lower(btrim($1)) AND status = 'active'
          FOR UPDATE",
    )
    .bind(login)
    .fetch_optional(&mut **tx)
    .await
}

async fn auditar(
    tx: &mut Transaction<'_, Postgres>,
    conta_id: i64,
    acao: &str,
    detalhe: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
         VALUES ('account', $1, $2, $3, $4)",
    )
    .bind(conta_id)
    .bind(acao)
    .bind(format!("account:{conta_id}"))
    .bind(detalhe)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
