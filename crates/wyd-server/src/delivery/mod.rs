//! Dreno de `ops.delivery_queue` no processo do servidor.
//!
//! A fila é a ponte única entre a web e o estado vivo (`ADR-POR-0002`): o portal enfileira e o
//! `wyd-server` aplica o efeito como `wyd_game`. O SQL do dreno não nasce aqui; ele vem de
//! [`wyd_db::repo::delivery`], que já reivindica a linha antes do efeito e a fecha depois.
//!
//! O worker roda **fora** do tick. O laço de jogo continua sem `await` de banco; a drenagem tem
//! intervalo e lote próprios, e uma passagem com erro de conexão não derruba as sondas.

use std::env;
use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::watch;
use wyd_db::repo::delivery::{drain, DrainReport};
use wyd_db::repo::RepoError;

/// Variável com a DSN do papel `wyd_game`; sem ela o worker não sobe.
pub const DSN_ENV: &str = "WYD_DB_URL_GAME";
/// Intervalo entre passagens, em milissegundos.
pub const INTERVALO_ENV: &str = "WYD_SERVER_DELIVERY_INTERVAL_MS";
/// Teto de linhas por passagem.
pub const LOTE_ENV: &str = "WYD_SERVER_DELIVERY_BATCH";
/// Intervalo padrão entre passagens.
pub const INTERVALO_PADRAO_MS: u64 = 1_000;
/// Lote padrão por passagem.
pub const LOTE_PADRAO: usize = 64;

/// Configuração do worker, lida do ambiente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// DSN do papel que drena a fila (`wyd_game`).
    pub url: String,
    /// Intervalo entre passagens.
    pub intervalo: Duration,
    /// Teto de linhas por passagem.
    pub lote: usize,
}

impl Config {
    /// Lê a configuração; `None` quando `WYD_DB_URL_GAME` está ausente ou vazia.
    ///
    /// Intervalo e lote inválidos caem nos padrões, sem derrubar o processo.
    #[must_use]
    pub fn do_ambiente() -> Option<Self> {
        let url = env::var(DSN_ENV).ok()?;
        let url = url.trim();
        if url.is_empty() {
            return None;
        }
        let intervalo_ms = env::var(INTERVALO_ENV)
            .ok()
            .and_then(|valor| valor.trim().parse::<u64>().ok())
            .filter(|ms| *ms > 0)
            .unwrap_or(INTERVALO_PADRAO_MS);
        let lote = env::var(LOTE_ENV)
            .ok()
            .and_then(|valor| valor.trim().parse::<usize>().ok())
            .filter(|lote| *lote > 0)
            .unwrap_or(LOTE_PADRAO);
        Some(Self {
            url: url.to_owned(),
            intervalo: Duration::from_millis(intervalo_ms),
            lote,
        })
    }
}

/// Worker de drenagem sobre o pool do papel `wyd_game`.
pub struct Dreno {
    pool: PgPool,
    lote: usize,
}

impl Dreno {
    /// Abre o pool com a DSN da configuração.
    ///
    /// # Errors
    ///
    /// Devolve o erro do driver quando a conexão não abre.
    pub async fn conectar(config: &Config) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(&config.url)
            .await?;
        Ok(Self {
            pool,
            lote: config.lote.max(1),
        })
    }

    /// Executa uma passagem do dreno de [`wyd_db::repo::delivery`].
    ///
    /// # Errors
    ///
    /// [`RepoError`] quando a conexão ou o commit falham; a linha corrente não commita.
    pub async fn uma_passagem(&self) -> Result<DrainReport, RepoError> {
        drain(&self.pool, self.lote).await
    }

    /// Drena até o `watch` virar `true`, uma passagem por intervalo.
    ///
    /// Erro de uma passagem é registrado e o worker continua; o processo só para pelo `watch`.
    pub async fn servir(&self, intervalo: Duration, mut parar: watch::Receiver<bool>) {
        let mut ticker = tokio::time::interval(intervalo.max(Duration::from_millis(1)));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    match self.uma_passagem().await {
                        Ok(relatorio) if relatorio.applied > 0 || relatorio.failed > 0 => {
                            eprintln!(
                                "event=delivery applied={} failed={}",
                                relatorio.applied, relatorio.failed
                            );
                        }
                        Ok(_) => {}
                        Err(erro) => eprintln!("event=delivery_erro erro={erro}"),
                    }
                }
                mudou = parar.changed() => {
                    if mudou.is_err() || *parar.borrow() {
                        break;
                    }
                }
            }
        }
    }
}
