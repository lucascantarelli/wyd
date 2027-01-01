//! Sessão/personagem persistidos do login CPSock via contrato C4 do `wyd-db`.
//!
//! O SQL, a transação e o mapeamento de constraint continuam no `wyd-db` (`AdaptadorCore`); o
//! servidor só encadeia os casos de uso do `wyd-core` e cumpre a porta
//! [`RepositorioSessao`]. A conexão de produção usa `WYD_DB_URL_GAME` (`wyd_game`).

use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::runtime::Runtime;
use wyd_db::adaptador::postgres::core_repository::AdaptadorCore;
use wyd_db::pool::Pool;

mod ambiente;
mod bau;
mod bonus;
mod canal;
mod derivacao;
mod gm;
mod personagem;
mod porta;
mod quest;
mod skill;
mod troca;
pub use ambiente::url_do_ambiente;

/// Adaptador PostgreSQL de sessão/personagem do canal.
pub struct SessaoPostgres {
    pool: PgPool,
    runtime: Option<Runtime>,
}

impl SessaoPostgres {
    /// Abre o pool assíncrono (usado por testes e por quem já tem runtime).
    ///
    /// # Errors
    ///
    /// Devolve o erro do driver quando a conexão não abre.
    pub async fn conectar(url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .acquire_timeout(Duration::from_secs(3))
            .connect(url)
            .await?;
        Ok(Self {
            pool,
            runtime: None,
        })
    }

    /// Monta o pool preguiçoso e mantém um runtime próprio para o login síncrono do CPSock.
    ///
    /// Não abre TCP no boot: banco indisponível deixa o listener de login de pé e cada login
    /// falha na primeira consulta, virando `StoreError::Unavailable` na porta. O erro aqui é só
    /// de runtime ou URL inválida, sempre sem DSN.
    ///
    /// # Errors
    ///
    /// Devolve uma linha de erro sem DSN quando o runtime não nasce ou a URL não monta o pool.
    pub fn abrir(url: &str) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .map_err(|erro| format!("runtime de sessão: {erro}"))?;
        let _entrada = runtime.enter();
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .acquire_timeout(Duration::from_secs(3))
            .connect_lazy(url)
            .map_err(|_| String::from("conexão de sessão: URL inválida"))?;
        Ok(Self {
            pool,
            runtime: Some(runtime),
        })
    }

    /// Monta o adaptador sobre um pool já aberto (molde dos testes reais).
    #[must_use]
    pub fn de(pool: PgPool) -> Self {
        Self {
            pool,
            runtime: None,
        }
    }

    /// Verdadeiro quando o banco configurado responde a `SELECT 1` em até 1 s.
    ///
    /// Não registra DSN nem erro do driver; devolve só o estado para a sonda `/ready`.
    #[must_use]
    pub fn banco_alcancavel(&self) -> bool {
        match &self.runtime {
            Some(runtime) => runtime.block_on(banco_responde(&self.pool)),
            None => match tokio::runtime::Handle::try_current() {
                Ok(handle)
                    if matches!(
                        handle.runtime_flavor(),
                        tokio::runtime::RuntimeFlavor::MultiThread
                    ) =>
                {
                    tokio::task::block_in_place(|| handle.block_on(banco_responde(&self.pool)))
                }
                _ => false,
            },
        }
    }

    pub(super) fn core(&self) -> AdaptadorCore {
        AdaptadorCore::de(Pool::de(self.pool.clone()))
    }

    pub(super) fn em_contexto<T>(&self, operacao: impl FnOnce() -> T) -> T {
        match &self.runtime {
            Some(runtime) => runtime.block_on(async move { operacao() }),
            None => operacao(),
        }
    }
}

async fn banco_responde(pool: &PgPool) -> bool {
    tokio::time::timeout(
        Duration::from_secs(1),
        sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(pool),
    )
    .await
    .is_ok_and(|resultado| resultado.is_ok())
}

#[cfg(test)]
mod testes;
