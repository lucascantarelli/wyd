//! Criação do pool a partir de DSN e configuração.
//!
//! Único ponto de `sqlx` fora dos adaptadores. O DSN chega como string redigida
//! na mensagem de erro; o valor original nunca é armazenado.

use crate::pool::configuracao::ConfiguracaoPool;

/// Pool opaco do crate. O `wyd-admin` não importa `sqlx::PgPool`.
#[derive(Debug, Clone)]
pub struct Pool {
    inner: sqlx::PgPool,
}

impl Pool {
    /// Cria o pool a partir do DSN e da configuração.
    ///
    /// # Errors
    ///
    /// [`crate::erro::ErroRepositorio::Indisponivel`] quando o banco não aceita a conexão.
    pub async fn criar(
        dsn: &str,
        config: &ConfiguracaoPool,
    ) -> Result<Self, crate::erro::ErroRepositorio> {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(config.max_conexoes)
            .acquire_timeout(config.prazo_aquisicao)
            .idle_timeout(Some(config.ociosidade_max))
            .max_lifetime(Some(config.vida_max))
            .connect(dsn)
            .await
            .map_err(|e| crate::erro::ErroRepositorio::Indisponivel {
                detail: crate::migracao::erro::redigir_dsn(&e.to_string()),
            })?;
        Ok(Self { inner: pool })
    }

    /// Adota um pool `sqlx` já aberto por quem monta a composição.
    pub fn de(pool: sqlx::PgPool) -> Self {
        Self { inner: pool }
    }

    /// Usuário atual do banco (`SELECT current_user`), para preflight de papel.
    pub async fn usuario_atual(&self) -> Result<String, crate::erro::ErroRepositorio> {
        let atual: String = sqlx::query_scalar("SELECT current_user")
            .fetch_one(&self.inner)
            .await
            .map_err(crate::erro::ErroRepositorio::driver)?;
        Ok(atual)
    }

    /// Acesso ao pool subjacente, para os adaptadores e para o `pool()` do chamador.
    pub fn inner(&self) -> &sqlx::PgPool {
        &self.inner
    }
}
