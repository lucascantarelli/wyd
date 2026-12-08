//! Transação de provisionamento de conta de jogo (`POST /accounts`, `RF-POR-004`).
//!
//! A conta e a carteira nascem na mesma transação, com o mesmo `Idempotency-Key` e uma linha de
//! `ops.audit_log`. O `SELECT pg_advisory_xact_lock` serializa a criação por pessoa, de modo que
//! duas chamadas concorrentes não furem o teto de cinco contas nem disputem a mesma vaga.
//!
//! O papel de runtime é `wyd_admin`; `0036` concede `SELECT`/`INSERT` em `game.account` e `INSERT`
//! em `game.account_wallet`. O `wyd_portal` continua sem `USAGE` em `game`, então esta é a única
//! porta de escrita da web — e ela é um comando autorizado, não acesso direto.

use super::{
    concluir_idempotencia, falhar_idempotencia, iniciar_idempotencia, Banco, ErroIdempotenciaSql,
    InicioSql, PRAZO_TRANSACAO,
};
use crate::acoes::conta::{CorpoConta, ErroConta, RespostaConta, MAX_CONTAS};
use crate::idempotencia::ContextoIdempotencia;
use sqlx::{Postgres, Transaction};
use tokio::time::timeout;

const CHAMADOR: &str = "portal";
const ROTA_CONTA: &str = "/accounts";
const ACAO_CONTA: &str = "admin.account.create";

/// Pedido de provisionamento já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoConta {
    /// Pessoa dona da conta nova.
    pub person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoConta,
}

/// Resultado de um provisionamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoConta {
    /// A conta e a carteira foram gravadas e auditadas.
    Executada(RespostaConta),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}

impl From<ErroIdempotenciaSql> for ErroConta {
    fn from(erro: ErroIdempotenciaSql) -> Self {
        match erro {
            ErroIdempotenciaSql::Reusada => ErroConta::IdempotenciaReusada,
            ErroIdempotenciaSql::EmExecucao => ErroConta::IdempotenciaEmExecucao,
            ErroIdempotenciaSql::BancoIndisponivel => ErroConta::BancoIndisponivel,
            ErroIdempotenciaSql::Interno => ErroConta::ErroInterno,
        }
    }
}

impl Banco {
    /// Cria a conta e a carteira com idempotência, trava por pessoa e auditoria.
    pub async fn criar_conta(&self, pedido: &PedidoConta) -> Result<ResultadoConta, ErroConta> {
        match timeout(PRAZO_TRANSACAO, self.criar_conta_interno(pedido)).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroConta::ErroInterno),
        }
    }

    async fn criar_conta_interno(&self, pedido: &PedidoConta) -> Result<ResultadoConta, ErroConta> {
        let mut tx = self
            .abrir_transacao_padrao(ErroConta::BancoIndisponivel, ErroConta::ErroInterno)
            .await?;
        let ctx = contexto_conta(pedido);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroConta::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoConta::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_conta(&mut tx, pedido).await {
            Ok(resposta) => {
                let corpo = resposta.para_json();
                if let Err(erro) = concluir_idempotencia(
                    &mut tx,
                    &ctx,
                    201,
                    &corpo,
                    Some(resposta.audit_id as u64),
                )
                .await
                {
                    let _ = tx.rollback().await;
                    return Err(ErroConta::from(erro));
                }
                tx.commit().await.map_err(|_| ErroConta::ErroInterno)?;
                Ok(ResultadoConta::Executada(resposta))
            }
            Err(erro)
                if matches!(
                    erro,
                    ErroConta::RegraViolacao
                        | ErroConta::PessoaNaoEncontrada
                        | ErroConta::SemVaga
                        | ErroConta::LoginEmUso
                ) =>
            {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroConta::from)?;
                tx.commit().await.map_err(|_| ErroConta::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }
}

fn contexto_conta(pedido: &PedidoConta) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(
        CHAMADOR,
        "POST",
        ROTA_CONTA,
        pedido.chave.clone(),
        &pedido.corpo_json,
    )
}

async fn persistir_conta(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoConta,
) -> Result<RespostaConta, ErroConta> {
    travar_por_pessoa(tx, pedido.person_id).await?;
    let slot = vaga_livre(tx, pedido.person_id).await?;
    let id = inserir_conta(tx, pedido, slot).await?;
    abrir_carteira(tx, id).await?;
    let audit_id = auditar_conta(tx, pedido, id, slot).await?;
    Ok(RespostaConta {
        id,
        slot,
        coin: 0,
        audit_id,
    })
}

/// Serializa a criação por pessoa: o teto de cinco contas e a escolha da vaga não correm em paralelo.
async fn travar_por_pessoa(
    tx: &mut Transaction<'_, Postgres>,
    person_id: i64,
) -> Result<(), ErroConta> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("game-account:{person_id}"))
        .execute(&mut **tx)
        .await
        .map_err(erro_sql_conta)?;
    Ok(())
}

/// Confere o teto de contas e escolhe a primeira vaga livre da pessoa.
async fn vaga_livre(tx: &mut Transaction<'_, Postgres>, person_id: i64) -> Result<i16, ErroConta> {
    let usadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM game.account WHERE person_id = $1 AND status <> 'closed'",
    )
    .bind(person_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(erro_sql_conta)?;
    if usadas >= MAX_CONTAS {
        return Err(ErroConta::SemVaga);
    }

    let ocupadas: Vec<i16> = sqlx::query_scalar(
        "SELECT slot FROM game.account WHERE person_id = $1 AND status <> 'closed'",
    )
    .bind(person_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(erro_sql_conta)?;
    (1..=MAX_CONTAS as i16)
        .find(|vaga| !ocupadas.contains(vaga))
        .ok_or(ErroConta::SemVaga)
}

/// Insere a conta sob savepoint, para traduzir a violação de login único sem abortar a transação.
async fn inserir_conta(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoConta,
    slot: i16,
) -> Result<i64, ErroConta> {
    sqlx::query("SAVEPOINT provisionar_conta")
        .execute(&mut **tx)
        .await
        .map_err(erro_sql_conta)?;
    let inserida = sqlx::query_scalar::<_, i64>(
        r#"
        INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id
        "#,
    )
    .bind(pedido.person_id)
    .bind(slot)
    .bind(&pedido.corpo.login)
    .bind(&pedido.corpo.password_hash)
    .bind(&pedido.corpo.pin_hash)
    .fetch_one(&mut **tx)
    .await;
    let id = match inserida {
        Ok(id) => id,
        Err(erro) => {
            sqlx::query("ROLLBACK TO SAVEPOINT provisionar_conta")
                .execute(&mut **tx)
                .await
                .map_err(erro_sql_conta)?;
            return Err(erro_sql_conta(erro));
        }
    };
    sqlx::query("RELEASE SAVEPOINT provisionar_conta")
        .execute(&mut **tx)
        .await
        .map_err(erro_sql_conta)?;
    Ok(id)
}

/// Abre a carteira zerada da conta nova.
async fn abrir_carteira(
    tx: &mut Transaction<'_, Postgres>,
    account_id: i64,
) -> Result<(), ErroConta> {
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)")
        .bind(account_id)
        .execute(&mut **tx)
        .await
        .map_err(erro_sql_conta)?;
    Ok(())
}

/// Registra a criação da conta na trilha de auditoria e devolve o `audit_id`.
async fn auditar_conta(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoConta,
    id: i64,
    slot: i16,
) -> Result<i64, ErroConta> {
    let detalhe = serde_json::json!({
        "login": pedido.corpo.login,
        "slot": slot,
        "trace_id": pedido.trace_id,
    })
    .to_string();
    sqlx::query_scalar::<_, i64>(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('person', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(pedido.person_id)
    .bind(ACAO_CONTA)
    .bind(format!("account:{id}"))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(erro_sql_conta)
}

fn erro_sql_conta(erro: sqlx::Error) -> ErroConta {
    match codigo(&erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroConta::BancoIndisponivel,
        Some("23505") => match constraint(&erro).as_deref() {
            Some("ux_account_login") => ErroConta::LoginEmUso,
            Some("ux_account_slot") => ErroConta::SemVaga,
            _ => ErroConta::ErroInterno,
        },
        Some("23503") => ErroConta::PessoaNaoEncontrada,
        Some("23514") => ErroConta::RegraViolacao,
        Some("55P03") => ErroConta::IdempotenciaEmExecucao,
        _ => ErroConta::ErroInterno,
    }
}

fn codigo(erro: &sqlx::Error) -> Option<String> {
    erro.as_database_error()
        .and_then(|erro| erro.code())
        .map(|codigo| codigo.into_owned())
}

fn constraint(erro: &sqlx::Error) -> Option<String> {
    erro.as_database_error()
        .and_then(|erro| erro.constraint())
        .map(str::to_string)
}
