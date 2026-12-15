//! Dreno de `ops.delivery_queue` no processo do servidor.
//!
//! A fila é a ponte única entre a web e o estado vivo (`ADR-POR-0002`): o portal enfileira e o
//! `wyd-server` aplica o efeito como `wyd_game`. O SQL do dreno não nasce aqui; ele vem de
//! [`wyd_db::porta::entrega`], que já reivindica a linha antes do efeito e a fecha depois.
//!
//! O worker roda **fora** do tick. O laço de jogo continua sem `await` de banco; a drenagem tem
//! intervalo e lote próprios, e uma passagem com erro de conexão não derruba as sondas.

use std::env;
use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::watch;
use wyd_db::erro::ErroRepositorio;

use crate::aplicacao::drenar_entrega;
use crate::dominio::entrega::AjusteDreno;
pub use crate::dominio::entrega::{INTERVALO_PADRAO_MS, LOTE_PADRAO};
use crate::porta::repositorio_entrega::{
    ErroEntrega, FuturoDreno, RelatorioDreno, RepositorioEntrega,
};

/// Variável com a DSN do papel `wyd_game`; sem ela o worker não sobe.
pub const DSN_ENV: &str = "WYD_DB_URL_GAME";
/// Intervalo entre passagens, em milissegundos.
pub const INTERVALO_ENV: &str = "WYD_SERVER_DELIVERY_INTERVAL_MS";
/// Teto de linhas por passagem.
pub const LOTE_ENV: &str = "WYD_SERVER_DELIVERY_BATCH";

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
        let intervalo = env::var(INTERVALO_ENV).ok();
        let lote = env::var(LOTE_ENV).ok();
        let ajuste = AjusteDreno::de_texto(intervalo.as_deref(), lote.as_deref());
        Some(Self {
            url: url.to_owned(),
            intervalo: ajuste.intervalo,
            lote: ajuste.lote,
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

    /// Executa uma passagem do dreno pelo caso de uso injetado.
    ///
    /// # Errors
    ///
    /// [`ErroEntrega`] quando a conexão ou o commit falham; a linha corrente não commita.
    pub async fn uma_passagem(&self) -> Result<RelatorioDreno, ErroEntrega> {
        drenar_entrega::executar(self, self.lote).await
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

impl RepositorioEntrega for Dreno {
    fn drenar<'a>(&'a self, lote: usize) -> FuturoDreno<'a> {
        Box::pin(async move {
            wyd_db::porta::entrega::drenar(&self.pool, lote)
                .await
                .map(|relatorio| RelatorioDreno {
                    applied: relatorio.applied,
                    failed: relatorio.failed,
                })
                .map_err(erro_entrega)
        })
    }
}

fn erro_entrega(erro: ErroRepositorio) -> ErroEntrega {
    match erro {
        ErroRepositorio::Indisponivel { detail } => ErroEntrega::Indisponivel { detail },
        outro => ErroEntrega::Indisponivel {
            detail: outro.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// As variáveis são do processo inteiro: os testes deste módulo rodam em série.
    static AMBIENTE: Mutex<()> = Mutex::new(());

    fn com_ambiente<T>(
        dsn: Option<&str>,
        intervalo: Option<&str>,
        lote: Option<&str>,
        f: impl FnOnce() -> T,
    ) -> T {
        let _guarda = AMBIENTE.lock().unwrap_or_else(|erro| erro.into_inner());
        let pares = [(DSN_ENV, dsn), (INTERVALO_ENV, intervalo), (LOTE_ENV, lote)];
        for (chave, valor) in pares {
            match valor {
                Some(valor) => env::set_var(chave, valor),
                None => env::remove_var(chave),
            }
        }
        let saida = f();
        for (chave, _) in pares {
            env::remove_var(chave);
        }
        saida
    }

    #[test]
    fn sem_dsn_o_worker_nao_sobe() {
        assert!(com_ambiente(None, None, None, Config::do_ambiente).is_none());
    }

    #[test]
    fn dsn_vazia_ou_so_espaco_nao_sobe() {
        assert!(com_ambiente(Some(""), None, None, Config::do_ambiente).is_none());
        assert!(com_ambiente(Some("   "), None, None, Config::do_ambiente).is_none());
    }

    #[test]
    fn sem_ajuste_usa_intervalo_e_lote_padrao() {
        let config = com_ambiente(
            Some(" postgres://wyd_game@localhost:55432/wyd "),
            None,
            None,
            Config::do_ambiente,
        )
        .expect("config");
        assert_eq!(config.url, "postgres://wyd_game@localhost:55432/wyd");
        assert_eq!(config.intervalo, Duration::from_millis(INTERVALO_PADRAO_MS));
        assert_eq!(config.lote, LOTE_PADRAO);
    }

    #[test]
    fn ajuste_valido_sobrepoe_os_padroes() {
        let config = com_ambiente(
            Some("postgres://x/y"),
            Some(" 250 "),
            Some("8"),
            Config::do_ambiente,
        )
        .expect("config");
        assert_eq!(config.intervalo, Duration::from_millis(250));
        assert_eq!(config.lote, 8);
    }

    #[test]
    fn ajuste_invalido_cai_no_padrao_sem_derrubar() {
        let config = com_ambiente(
            Some("postgres://x/y"),
            Some("0"),
            Some("abc"),
            Config::do_ambiente,
        )
        .expect("config");
        assert_eq!(config.intervalo, Duration::from_millis(INTERVALO_PADRAO_MS));
        assert_eq!(config.lote, LOTE_PADRAO);
    }

    // Sem banco: só a recusa do driver.
    #[tokio::test]
    async fn conectar_sem_servidor_devolve_erro() {
        let config = Config {
            url: "postgres://127.0.0.1:1/wyd".to_owned(),
            intervalo: Duration::from_millis(1),
            lote: 1,
        };
        assert!(Dreno::conectar(&config).await.is_err());
    }

    // Pool preguiçoso inalcançável: cada passagem falha, e o laço só para pelo `watch`.
    #[tokio::test]
    async fn servir_drena_ate_o_sinal_de_parada() {
        // `acquire_timeout` curto: sem ele a passagem fica 30 s esperando conexão e o
        // laço não chega ao sinal de parada dentro do teste.
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_millis(100))
            .connect_lazy("postgres://127.0.0.1:1/wyd")
            .expect("pool");
        let dreno = Dreno { pool, lote: 4 };
        let (parar, receptor) = watch::channel(false);
        let tarefa =
            tokio::spawn(async move { dreno.servir(Duration::from_millis(5), receptor).await });
        tokio::time::sleep(Duration::from_millis(30)).await;
        parar.send(true).expect("sinal");
        tokio::time::timeout(Duration::from_secs(5), tarefa)
            .await
            .expect("parada")
            .expect("tarefa");
    }
}
