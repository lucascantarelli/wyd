//! Conexão, pool e transações do `wyd-admin` (contrato C4, página `banco.md`).
//!
//! O processo usa **um pool por processo** e uma transação por mutação. A
//! transação roda em `READ COMMITTED`, com `statement_timeout` de 2 s,
//! `lock_timeout` de 1,5 s (mais restritivo, para o `55P03` da chave chegar
//! antes do deadline) e deadline de 2 s no processo. O papel de runtime é
//! `wyd_admin`; o preflight recusa subir com qualquer outro `current_user`.
//!
//! A idempotência (`ops.idempotency_record`, `0033`), a moderação
//! (`game.account_moderation` + `ops.audit_log`), a carteira, a configuração de
//! canal (`game.server_channel` + `ops.audit_log`), o imposto de cidade e o preço
//! de item (`game.city`/`game.item_price` + `ops.audit_log`), a custódia de item
//! (`game.character_item` + `game.market_escrow`) e o kick/broadcast
//! (`game.session`/`ops.audit_log`) e o provisionamento de conta (`game.account`/`game.account_wallet`
//! + `ops.audit_log`, `RF-POR-004`) são escritas na mesma transação da ação.
//!
//! O kick e o broadcast mantêm a transação aberta enquanto esperam o ack do
//! `wyd-server` (prazo de 1,5 s). Isso reserva a chave antes do efeito externo e
//! impede que duas chamadas concorrentes com a mesma chave enviem o comando duas
//! vezes; a escrita local só é publicada depois do ack. As demais ações não
//! chamam o `wyd-server`.

use crate::acoes::canal::ErroCanal;
use crate::acoes::carteira::ErroCarteira;
use crate::acoes::controle::ErroControle;
use crate::acoes::economia::ErroEconomia;
use crate::acoes::mercado::ErroMercado;
use crate::acoes::moderacao::{CorpoModeracao, ErroModeracao, RespostaModeracao};
use crate::idempotencia::ContextoIdempotencia;
use serde_json::Value;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{Postgres, Transaction};
use std::fmt;
use std::time::Duration;
use tokio::time::timeout;

mod canal;
mod carteira;
mod conta;
mod controle;
mod economia;
mod mercado;
mod resultado;
pub use canal::{PedidoCanal, ResultadoCanal};
pub use carteira::{PedidoAjuste, ResultadoAjuste};
pub use conta::{PedidoConta, ResultadoConta};
pub use controle::{PedidoBroadcast, PedidoKick, ResultadoBroadcast, ResultadoKick};
pub use economia::{PedidoImposto, PedidoPreco, ResultadoImposto, ResultadoPreco};
pub use mercado::{
    PedidoCancelamento, PedidoCustodia, PedidoDevolucao, PedidoEntrega, PedidoMovimento,
    ResultadoCustodia, ResultadoMovimento,
};
pub use resultado::ResultadoAcao;

/// Deadline da transação no processo.
pub const PRAZO_TRANSACAO: Duration = Duration::from_secs(2);
/// Deadline de aquisição de conexão do pool.
pub const PRAZO_AQUISICAO: Duration = Duration::from_secs(30);
/// Conexões máximas do pool por processo.
pub const MAX_CONEXOES: u32 = 10;
/// Tempo ocioso antes de o pool fechar uma conexão.
pub const OCIOSIDADE_MAX: Duration = Duration::from_secs(600);
/// Vida máxima de uma conexão do pool.
pub const VIDA_MAX: Duration = Duration::from_secs(1800);

const CHAMADOR: &str = "portal";
const ACAO_MODERACAO: &str = "admin.account.moderate";
const ROTA_MODERACAO: &str = "/accounts/{id}/moderation";
const ROTA_CARTEIRA: &str = "/accounts/{id}/wallet-adjustments";

/// Erro de conexão ou consulta do pool.
#[derive(Debug)]
pub enum ErroBanco {
    /// O pool não conseguiu abrir conexão.
    Conexao(sqlx::Error),
    /// `current_user` não é o papel de runtime esperado.
    PapelInesperado(String),
}

impl fmt::Display for ErroBanco {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroBanco::Conexao(erro) => write!(f, "falha de conexao: {erro}"),
            ErroBanco::PapelInesperado(papel) => {
                write!(f, "papel inesperado: {papel} (esperado wyd_admin)")
            }
        }
    }
}

impl std::error::Error for ErroBanco {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroBanco::Conexao(erro) => Some(erro),
            ErroBanco::PapelInesperado(_) => None,
        }
    }
}

impl From<sqlx::Error> for ErroBanco {
    fn from(erro: sqlx::Error) -> Self {
        ErroBanco::Conexao(erro)
    }
}

/// Pedido de moderação já validado na forma e pronto para a transação.
#[derive(Debug, Clone)]
pub struct PedidoModeracao {
    /// Conta alvo do caminho.
    pub conta_id: i64,
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoModeracao,
}

/// Resultado de uma moderação persistida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoModeracao {
    /// A ação executou e foi auditada.
    Executada(RespostaModeracao),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}

/// Estado de uma ação consultada por `GET /actions/{key}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoAcao {
    /// Ação concluída, com status e corpo gravados.
    Concluida {
        /// Status HTTP original.
        status: u16,
        /// Corpo original.
        corpo: String,
    },
    /// Ação registrada como falha.
    Falha,
}

enum InicioSql {
    Executar,
    Replay { status: u16, corpo: String },
}

/// Falha dos helpers de idempotência, traduzida por cada ação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ErroIdempotenciaSql {
    Reusada,
    EmExecucao,
    BancoIndisponivel,
    Interno,
}

impl From<ErroIdempotenciaSql> for ErroModeracao {
    fn from(erro: ErroIdempotenciaSql) -> Self {
        match erro {
            ErroIdempotenciaSql::Reusada => ErroModeracao::IdempotenciaReusada,
            ErroIdempotenciaSql::EmExecucao => ErroModeracao::IdempotenciaEmExecucao,
            ErroIdempotenciaSql::BancoIndisponivel => ErroModeracao::BancoIndisponivel,
            ErroIdempotenciaSql::Interno => ErroModeracao::ErroInterno,
        }
    }
}

impl From<ErroIdempotenciaSql> for ErroCarteira {
    fn from(erro: ErroIdempotenciaSql) -> Self {
        match erro {
            ErroIdempotenciaSql::Reusada => ErroCarteira::IdempotenciaReusada,
            ErroIdempotenciaSql::EmExecucao => ErroCarteira::IdempotenciaEmExecucao,
            ErroIdempotenciaSql::BancoIndisponivel => ErroCarteira::BancoIndisponivel,
            ErroIdempotenciaSql::Interno => ErroCarteira::ErroInterno,
        }
    }
}

impl From<ErroIdempotenciaSql> for ErroCanal {
    fn from(erro: ErroIdempotenciaSql) -> Self {
        match erro {
            ErroIdempotenciaSql::Reusada => ErroCanal::IdempotenciaReusada,
            ErroIdempotenciaSql::EmExecucao => ErroCanal::IdempotenciaEmExecucao,
            ErroIdempotenciaSql::BancoIndisponivel => ErroCanal::BancoIndisponivel,
            ErroIdempotenciaSql::Interno => ErroCanal::ErroInterno,
        }
    }
}

impl From<ErroIdempotenciaSql> for ErroControle {
    fn from(erro: ErroIdempotenciaSql) -> Self {
        match erro {
            ErroIdempotenciaSql::Reusada => ErroControle::IdempotenciaReusada,
            ErroIdempotenciaSql::EmExecucao => ErroControle::IdempotenciaEmExecucao,
            ErroIdempotenciaSql::BancoIndisponivel => ErroControle::BancoIndisponivel,
            ErroIdempotenciaSql::Interno => ErroControle::ErroInterno,
        }
    }
}

impl From<ErroIdempotenciaSql> for ErroEconomia {
    fn from(erro: ErroIdempotenciaSql) -> Self {
        match erro {
            ErroIdempotenciaSql::Reusada => ErroEconomia::IdempotenciaReusada,
            ErroIdempotenciaSql::EmExecucao => ErroEconomia::IdempotenciaEmExecucao,
            ErroIdempotenciaSql::BancoIndisponivel => ErroEconomia::BancoIndisponivel,
            ErroIdempotenciaSql::Interno => ErroEconomia::ErroInterno,
        }
    }
}

impl From<ErroIdempotenciaSql> for ErroMercado {
    fn from(erro: ErroIdempotenciaSql) -> Self {
        match erro {
            ErroIdempotenciaSql::Reusada => ErroMercado::IdempotenciaReusada,
            ErroIdempotenciaSql::EmExecucao => ErroMercado::IdempotenciaEmExecucao,
            ErroIdempotenciaSql::BancoIndisponivel => ErroMercado::BancoIndisponivel,
            ErroIdempotenciaSql::Interno => ErroMercado::ErroInterno,
        }
    }
}

/// Pool e transações do `wyd-admin`.
#[derive(Debug, Clone)]
pub struct Banco {
    pool: PgPool,
}

impl Banco {
    /// Abre o pool com os defaults documentados e confere `current_user`.
    ///
    /// Defaults: 10 conexões, aquisição em até 30 s, ociosidade de 10 min e
    /// vida máxima de 30 min.
    pub async fn conectar(dsn: &str) -> Result<Self, ErroBanco> {
        let pool = PgPoolOptions::new()
            .max_connections(MAX_CONEXOES)
            .acquire_timeout(PRAZO_AQUISICAO)
            .idle_timeout(OCIOSIDADE_MAX)
            .max_lifetime(VIDA_MAX)
            .connect(dsn)
            .await?;
        Self::com_pool(pool).await
    }

    /// Usa um pool já aberto e confere `current_user`.
    pub async fn com_pool(pool: PgPool) -> Result<Self, ErroBanco> {
        let banco = Self { pool };
        banco.verificar_papel().await?;
        Ok(banco)
    }

    /// Pool subjacente (consulta e testes).
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Abre a transação padrão das ações: `READ COMMITTED`, 2 s de statement,
    /// 1,5 s de lock e deadline de 2 s no processo.
    ///
    /// Cada ação informa quais variantes do seu próprio erro representam banco
    /// indisponível e falha interna; o helper não conhece o domínio da rota.
    pub(super) async fn abrir_transacao_padrao<E>(
        &self,
        banco_indisponivel: E,
        erro_interno: E,
    ) -> Result<Transaction<'_, Postgres>, E>
    where
        E: Copy,
    {
        let mut tx = self.pool.begin().await.map_err(|_| banco_indisponivel)?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
            .execute(&mut *tx)
            .await
            .map_err(|_| erro_interno)?;
        sqlx::query("SET LOCAL statement_timeout = '2s'")
            .execute(&mut *tx)
            .await
            .map_err(|_| erro_interno)?;
        // O deadline do processo começa antes do `BEGIN`; 1,5 s mantém o
        // `55P03` da chave abaixo do teto de 2 s e devolve 409, não 500.
        sqlx::query("SET LOCAL lock_timeout = '1500ms'")
            .execute(&mut *tx)
            .await
            .map_err(|_| erro_interno)?;
        Ok(tx)
    }

    /// Recusa qualquer `current_user` diferente de `wyd_admin`.
    pub async fn verificar_papel(&self) -> Result<(), ErroBanco> {
        let atual: String = sqlx::query_scalar("SELECT current_user")
            .fetch_one(&self.pool)
            .await?;
        if atual != "wyd_admin" {
            return Err(ErroBanco::PapelInesperado(atual));
        }
        Ok(())
    }

    /// `/ready`: faz um `SELECT` real e devolve `false` se o pool ou o banco falhar.
    pub async fn pronto(&self) -> bool {
        let consulta = sqlx::query_scalar::<_, i32>("SELECT 1 FROM ops.idempotency_record LIMIT 0")
            .fetch_optional(&self.pool);
        matches!(timeout(PRAZO_TRANSACAO, consulta).await, Ok(Ok(_)))
    }

    /// Executa a moderação com idempotência, auditoria e rollback.
    ///
    /// A linha de `ops.idempotency_record` é reservada com `SAVEPOINT`; o replay
    /// de uma ação concluída não reexecuta nada. Erros de infraestrutura
    /// desfazem a transação inteira. `55P03` na chave vira
    /// [`ErroModeracao::IdempotenciaEmExecucao`].
    pub async fn moderar(
        &self,
        pedido: &PedidoModeracao,
    ) -> Result<ResultadoModeracao, ErroModeracao> {
        match timeout(PRAZO_TRANSACAO, self.moderar_interno(pedido)).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroModeracao::ErroInterno),
        }
    }

    async fn moderar_interno(
        &self,
        pedido: &PedidoModeracao,
    ) -> Result<ResultadoModeracao, ErroModeracao> {
        let mut tx = self.abrir_transacao().await?;
        let ctx = contexto(pedido);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroModeracao::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoModeracao::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_moderacao(&mut tx, pedido).await {
            Ok(resposta) => {
                let corpo = resposta.para_json();
                if let Err(erro) =
                    concluir_idempotencia(&mut tx, &ctx, 200, &corpo, Some(resposta.audit_id)).await
                {
                    let _ = tx.rollback().await;
                    return Err(ErroModeracao::from(erro));
                }
                tx.commit().await.map_err(|_| ErroModeracao::ErroInterno)?;
                Ok(ResultadoModeracao::Executada(resposta))
            }
            Err(erro)
                if matches!(
                    erro,
                    ErroModeracao::ContaNaoEncontrada
                        | ErroModeracao::EstadoDivergente
                        | ErroModeracao::MotivoInvalido
                        | ErroModeracao::StaffInvalido
                ) =>
            {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroModeracao::from)?;
                tx.commit().await.map_err(|_| ErroModeracao::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }

    async fn abrir_transacao(&self) -> Result<Transaction<'_, Postgres>, ErroModeracao> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|_| ErroModeracao::BancoIndisponivel)?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroModeracao::ErroInterno)?;
        sqlx::query("SET LOCAL statement_timeout = '2s'")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroModeracao::ErroInterno)?;
        // O deadline do processo começa antes do `BEGIN`; um `lock_timeout`
        // igual a 2 s perderia a corrida e devolveria 500 em vez do 409 de
        // `ADM_IDEMPOTENCY_IN_PROGRESS`. 1,5 s mantém o teto abaixo do deadline.
        sqlx::query("SET LOCAL lock_timeout = '1500ms'")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroModeracao::ErroInterno)?;
        Ok(tx)
    }

    /// Consulta uma ação concluída ou falha por `(caller, key)`.
    ///
    /// A rota do contrato não carrega método/rota-modelo; a consulta usa o
    /// chamador fixo `portal` e a chave, pegando a linha mais recente. A
    /// ambiguidade entre rotas está registrada como ponto aberto na página.
    pub async fn consultar_acao(&self, chave: &str) -> Result<Option<EstadoAcao>, ErroBanco> {
        let linha = sqlx::query_as::<_, (String, Option<i16>, Option<String>)>(
            r#"
            SELECT state, status_code, response_body::text
              FROM ops.idempotency_record
             WHERE caller = $1
               AND key = $2
               AND state IN ('completed', 'failed')
             ORDER BY created_at DESC
             LIMIT 1
            "#,
        )
        .bind(CHAMADOR)
        .bind(chave)
        .fetch_optional(&self.pool)
        .await?;

        match linha {
            None => Ok(None),
            Some((estado, _, _)) if estado == "failed" => Ok(Some(EstadoAcao::Falha)),
            Some((estado, Some(status), corpo)) if estado == "completed" => {
                Ok(Some(EstadoAcao::Concluida {
                    status: status as u16,
                    corpo: corpo.unwrap_or_else(|| "{}".to_string()),
                }))
            }
            Some(_) => Ok(None),
        }
    }
}

fn contexto(pedido: &PedidoModeracao) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(
        CHAMADOR,
        "POST",
        ROTA_MODERACAO,
        pedido.chave.clone(),
        &pedido.corpo_json,
    )
}

async fn iniciar_idempotencia(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
) -> Result<InicioSql, ErroIdempotenciaSql> {
    sqlx::query("SAVEPOINT idempotencia")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroIdempotenciaSql::Interno)?;

    let inserir = sqlx::query(
        r#"
        INSERT INTO ops.idempotency_record
               (caller, method, route, key, body_sha256, state)
        VALUES ($1, $2, $3, $4, $5, 'in_progress')
        "#,
    )
    .bind(&ctx.chamador)
    .bind(&ctx.metodo)
    .bind(&ctx.rota)
    .bind(&ctx.chave)
    .bind(&ctx.body_sha256)
    .execute(&mut **tx)
    .await;

    match inserir {
        Ok(_) => {
            sqlx::query("RELEASE SAVEPOINT idempotencia")
                .execute(&mut **tx)
                .await
                .map_err(|_| ErroIdempotenciaSql::Interno)?;
            Ok(InicioSql::Executar)
        }
        Err(erro) if codigo_sql(&erro).as_deref() == Some("23505") => {
            sqlx::query("ROLLBACK TO SAVEPOINT idempotencia")
                .execute(&mut **tx)
                .await
                .map_err(|_| ErroIdempotenciaSql::Interno)?;
            let linha = sqlx::query_as::<_, (String, Option<i16>, Option<String>, String)>(
                r#"
                SELECT state, status_code, response_body::text, body_sha256
                  FROM ops.idempotency_record
                 WHERE caller = $1 AND method = $2 AND route = $3 AND key = $4
                 FOR UPDATE
                "#,
            )
            .bind(&ctx.chamador)
            .bind(&ctx.metodo)
            .bind(&ctx.rota)
            .bind(&ctx.chave)
            .fetch_one(&mut **tx)
            .await
            .map_err(|erro| erro_sql_idempotencia(&erro))?;

            let (estado, status, corpo, hash) = linha;
            if hash != ctx.body_sha256 {
                return Err(ErroIdempotenciaSql::Reusada);
            }
            match estado.as_str() {
                "completed" => Ok(InicioSql::Replay {
                    status: status.unwrap_or(200) as u16,
                    corpo: corpo.unwrap_or_else(|| "{}".to_string()),
                }),
                "failed" => {
                    sqlx::query(
                        r#"
                        UPDATE ops.idempotency_record
                           SET state = 'in_progress',
                               status_code = NULL,
                               response_body = NULL,
                               closed_at = NULL
                         WHERE caller = $1 AND method = $2 AND route = $3 AND key = $4
                           AND state = 'failed'
                        "#,
                    )
                    .bind(&ctx.chamador)
                    .bind(&ctx.metodo)
                    .bind(&ctx.rota)
                    .bind(&ctx.chave)
                    .execute(&mut **tx)
                    .await
                    .map_err(|erro| erro_sql_idempotencia(&erro))?;
                    Ok(InicioSql::Executar)
                }
                _ => Err(ErroIdempotenciaSql::EmExecucao),
            }
        }
        Err(erro) if codigo_sql(&erro).as_deref() == Some("55P03") => {
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT idempotencia")
                .execute(&mut **tx)
                .await;
            Err(ErroIdempotenciaSql::EmExecucao)
        }
        Err(erro) => Err(erro_sql_idempotencia(&erro)),
    }
}

async fn persistir_moderacao(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoModeracao,
) -> Result<RespostaModeracao, ErroModeracao> {
    let atual: Option<bool> = sqlx::query_scalar(
        "SELECT blocked FROM game.account_moderation WHERE account_id = $1 FOR UPDATE",
    )
    .bind(pedido.conta_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|erro| erro_sql(&erro))?;

    if atual.is_none() && pedido.corpo.expected_blocked {
        // `expected_blocked=true` com linha ausente: distingue conta inexistente
        // (404 pela FK) de estado divergente (409) sem `SELECT` em `game.account`.
        if !conta_existe(tx, pedido.conta_id).await? {
            return Err(ErroModeracao::ContaNaoEncontrada);
        }
    }

    let antes = atual.unwrap_or(false);
    if antes != pedido.corpo.expected_blocked {
        return Err(ErroModeracao::EstadoDivergente);
    }
    pedido.corpo.validar()?;

    sqlx::query("SAVEPOINT moderacao")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroModeracao::ErroInterno)?;

    let motivo = if pedido.corpo.blocked {
        pedido.corpo.reason.as_deref()
    } else {
        None
    };
    let staff_bloqueio = if pedido.corpo.blocked {
        Some(pedido.staff_person_id)
    } else {
        None
    };

    let gravado = sqlx::query_as::<_, (bool, Option<String>)>(
        r#"
        INSERT INTO game.account_moderation
               (account_id, blocked, reason, blocked_by, blocked_at)
        VALUES ($1, $2, COALESCE($3, ''), $4,
                CASE WHEN $2 THEN now() ELSE NULL END)
        ON CONFLICT (account_id) DO UPDATE
           SET blocked = EXCLUDED.blocked,
               blocked_at = CASE WHEN EXCLUDED.blocked THEN now() ELSE NULL END,
               reason = CASE WHEN EXCLUDED.blocked
                             THEN EXCLUDED.reason
                             ELSE game.account_moderation.reason END,
               blocked_by = CASE WHEN EXCLUDED.blocked
                                 THEN EXCLUDED.blocked_by
                                 ELSE game.account_moderation.blocked_by END
        RETURNING blocked,
                  to_char(blocked_at AT TIME ZONE 'UTC',
                          'YYYY-MM-DD"T"HH24:MI:SS"Z"')
        "#,
    )
    .bind(pedido.conta_id)
    .bind(pedido.corpo.blocked)
    .bind(motivo)
    .bind(staff_bloqueio)
    .fetch_one(&mut **tx)
    .await;

    let (blocked, blocked_at) = match gravado {
        Ok(linha) => {
            sqlx::query("RELEASE SAVEPOINT moderacao")
                .execute(&mut **tx)
                .await
                .map_err(|_| ErroModeracao::ErroInterno)?;
            linha
        }
        Err(erro) => {
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT moderacao")
                .execute(&mut **tx)
                .await;
            if codigo_sql(&erro).as_deref() == Some("23503") {
                return Err(match constraint_sql(&erro).as_deref() {
                    Some("fk_account_moderation_account") => ErroModeracao::ContaNaoEncontrada,
                    Some("fk_account_moderation_autor") => ErroModeracao::StaffInvalido,
                    _ => ErroModeracao::ErroInterno,
                });
            }
            return Err(erro_sql(&erro));
        }
    };

    let detalhe = serde_json::json!({
        "before": { "blocked": antes },
        "after": { "blocked": blocked },
        "trace_id": pedido.trace_id,
    })
    .to_string();
    let audit_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('person', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(pedido.staff_person_id)
    .bind(ACAO_MODERACAO)
    .bind(format!("account:{}", pedido.conta_id))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|erro| erro_sql(&erro))?;

    Ok(RespostaModeracao {
        account_id: pedido.conta_id,
        blocked,
        blocked_at,
        audit_id: audit_id as u64,
    })
}

async fn conta_existe(
    tx: &mut Transaction<'_, Postgres>,
    conta_id: i64,
) -> Result<bool, ErroModeracao> {
    sqlx::query("SAVEPOINT conta")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroModeracao::ErroInterno)?;
    let inserir = sqlx::query(
        "INSERT INTO game.account_moderation (account_id) VALUES ($1)
         ON CONFLICT (account_id) DO NOTHING",
    )
    .bind(conta_id)
    .execute(&mut **tx)
    .await;
    let _ = sqlx::query("ROLLBACK TO SAVEPOINT conta")
        .execute(&mut **tx)
        .await;
    match inserir {
        Ok(_) => Ok(true),
        Err(erro) if codigo_sql(&erro).as_deref() == Some("23503") => Ok(false),
        Err(erro) => Err(erro_sql(&erro)),
    }
}

async fn concluir_idempotencia(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
    status: u16,
    corpo: &str,
    audit_id: Option<u64>,
) -> Result<(), ErroIdempotenciaSql> {
    serde_json::from_str::<Value>(corpo).map_err(|_| ErroIdempotenciaSql::Interno)?;
    let linhas = sqlx::query(
        r#"
        UPDATE ops.idempotency_record
           SET state = 'completed',
               status_code = $5,
               response_body = $6::jsonb,
               audit_id = $7,
               closed_at = now()
         WHERE caller = $1 AND method = $2 AND route = $3 AND key = $4
           AND state = 'in_progress'
        "#,
    )
    .bind(&ctx.chamador)
    .bind(&ctx.metodo)
    .bind(&ctx.rota)
    .bind(&ctx.chave)
    .bind(status as i16)
    .bind(corpo)
    .bind(audit_id.map(|id| id as i64))
    .execute(&mut **tx)
    .await
    .map_err(|erro| erro_sql_idempotencia(&erro))?
    .rows_affected();
    if linhas != 1 {
        return Err(ErroIdempotenciaSql::Interno);
    }
    Ok(())
}

async fn falhar_idempotencia(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
) -> Result<(), ErroIdempotenciaSql> {
    sqlx::query(
        r#"
        UPDATE ops.idempotency_record
           SET state = 'failed',
               status_code = NULL,
               response_body = NULL,
               closed_at = now()
         WHERE caller = $1 AND method = $2 AND route = $3 AND key = $4
           AND state = 'in_progress'
        "#,
    )
    .bind(&ctx.chamador)
    .bind(&ctx.metodo)
    .bind(&ctx.rota)
    .bind(&ctx.chave)
    .execute(&mut **tx)
    .await
    .map_err(|erro| erro_sql_idempotencia(&erro))?;
    Ok(())
}

fn codigo_sql(erro: &sqlx::Error) -> Option<String> {
    erro.as_database_error()
        .and_then(|erro| erro.code())
        .map(|codigo| codigo.into_owned())
}

fn constraint_sql(erro: &sqlx::Error) -> Option<String> {
    erro.as_database_error()
        .and_then(|erro| erro.constraint())
        .map(str::to_string)
}

fn erro_sql_idempotencia(erro: &sqlx::Error) -> ErroIdempotenciaSql {
    match codigo_sql(erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroIdempotenciaSql::BancoIndisponivel,
        _ => ErroIdempotenciaSql::Interno,
    }
}

fn erro_sql(erro: &sqlx::Error) -> ErroModeracao {
    match codigo_sql(erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroModeracao::BancoIndisponivel,
        Some("23503") => ErroModeracao::ContaNaoEncontrada,
        Some("23514") => ErroModeracao::MotivoInvalido,
        Some("55P03") => ErroModeracao::IdempotenciaEmExecucao,
        _ => ErroModeracao::ErroInterno,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::idempotencia::hash_canonico;

    #[test]
    fn hash_do_contexto_e_canonico() {
        let pedido = PedidoModeracao {
            conta_id: 1,
            staff_person_id: 2,
            trace_id: "t".into(),
            chave: "chave-de-teste-0001".into(),
            corpo_json: r#"{"b":1,"a":2}"#.into(),
            corpo: CorpoModeracao {
                blocked: true,
                reason: Some("x".into()),
                expected_blocked: false,
            },
        };
        let ctx = contexto(&pedido);
        assert_eq!(ctx.body_sha256, hash_canonico(r#"{"a":2,"b":1}"#));
    }
}
