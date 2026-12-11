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
mod conteudo;
mod controle;
mod economia;
mod mercado;
mod moderacao;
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

use moderacao::persistir as persistir_moderacao;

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

    match reservar_chave(tx, ctx).await {
        Ok(()) => {
            soltar_savepoint(tx).await?;
            Ok(InicioSql::Executar)
        }
        Err(ReservaFalhou::ChaveRepetida) => reabrir_ou_replay(tx, ctx).await,
        Err(ReservaFalhou::Bloqueio) => {
            reverter_savepoint(tx).await?;
            Err(ErroIdempotenciaSql::EmExecucao)
        }
        Err(ReservaFalhou::Sql(erro)) => Err(erro),
    }
}

/// Por que a reserva da chave não gravou a linha.
enum ReservaFalhou {
    /// A chave já existe (`23505`): cabe replay ou reabertura.
    ChaveRepetida,
    /// A transação não pôde travar a linha (`55P03`).
    Bloqueio,
    /// Qualquer outro erro de banco, já traduzido.
    Sql(ErroIdempotenciaSql),
}

/// Insere a chave como `in_progress`; a `SAVEPOINT idempotencia` é do chamador.
async fn reservar_chave(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
) -> Result<(), ReservaFalhou> {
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
        Ok(_) => Ok(()),
        Err(erro) if codigo_sql(&erro).as_deref() == Some("23505") => {
            Err(ReservaFalhou::ChaveRepetida)
        }
        Err(erro) if codigo_sql(&erro).as_deref() == Some("55P03") => Err(ReservaFalhou::Bloqueio),
        Err(erro) => Err(ReservaFalhou::Sql(erro_sql_idempotencia(&erro))),
    }
}

/// Linha da chave já existente: `(estado, status, corpo, hash do corpo)`.
type LinhaIdempotencia = (String, Option<i16>, Option<String>, String);

/// Chave repetida: devolve replay quando concluída, reabre quando falhou, `409` em execução.
async fn reabrir_ou_replay(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
) -> Result<InicioSql, ErroIdempotenciaSql> {
    reverter_savepoint(tx).await?;
    let (estado, status, corpo, hash) = travar_registro(tx, ctx).await?;
    if hash != ctx.body_sha256 {
        return Err(ErroIdempotenciaSql::Reusada);
    }
    match estado.as_str() {
        "completed" => Ok(InicioSql::Replay {
            status: status.unwrap_or(200) as u16,
            corpo: corpo.unwrap_or_else(|| "{}".to_string()),
        }),
        "failed" => {
            reabrir_chave(tx, ctx).await?;
            Ok(InicioSql::Executar)
        }
        _ => Err(ErroIdempotenciaSql::EmExecucao),
    }
}

/// Lê a linha da chave` FOR UPDATE`; quem chama já reverteu o savepoint da tentativa.
async fn travar_registro(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
) -> Result<LinhaIdempotencia, ErroIdempotenciaSql> {
    sqlx::query_as::<_, LinhaIdempotencia>(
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
    .map_err(|erro| erro_sql_idempotencia(&erro))
}

/// Reabre uma chave gravada como `failed` para nova execução.
async fn reabrir_chave(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &ContextoIdempotencia,
) -> Result<(), ErroIdempotenciaSql> {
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
    Ok(())
}

/// Solta a `SAVEPOINT idempotencia` mantendo o efeito da reserva.
async fn soltar_savepoint(tx: &mut Transaction<'_, Postgres>) -> Result<(), ErroIdempotenciaSql> {
    sqlx::query("RELEASE SAVEPOINT idempotencia")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroIdempotenciaSql::Interno)?;
    Ok(())
}

/// Desfaz a inserção falha mantendo a transação viva.
async fn reverter_savepoint(tx: &mut Transaction<'_, Postgres>) -> Result<(), ErroIdempotenciaSql> {
    sqlx::query("ROLLBACK TO SAVEPOINT idempotencia")
        .execute(&mut **tx)
        .await
        .map_err(|_| ErroIdempotenciaSql::Interno)?;
    Ok(())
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
