//! Sonda de boot do `wyd-db` — `CAP-39` / `RNF-DB-005`.
//!
//! Marco declarado no registro da medição
//! (`planejamento-1.0.0/wyd-db/tests/alvos/sistema-pg.md` §2):
//!
//! - **`t0`** — primeira instrução de `main` (carregador e runtime antes de `main` ficam fora);
//! - **`t1`** — primeiro `acquire()` bem-sucedido do `PgPool`.
//!
//! O pool abre com `connect_lazy`, então a conexão de verdade (TCP, TLS e startup do PostgreSQL)
//! acontece **dentro** da janela medida; `t1` é o instante em que o pool entrega a primeira conexão
//! utilizável. Isto é o boot do **processo `wyd-db`**, não o boot do `wyd-server`: "até a primeira
//! conexão aceita" é de `WYDSRV-F1`/`RNF-SRV-002`.
//!
//! Uso: `WYD_DB_BOOT_DSN=postgres://... wyd-db-boot`
//!
//! Saída: uma linha JSON, `{"marco":"primeira_conexao_do_pool","boot_us":N,"servidor":"..."}`.
//! Nunca imprime a DSN — ela pode conter senha.

use std::process::ExitCode;
use std::str::FromStr;
use std::time::{Duration, Instant};

use sqlx::postgres::PgPoolOptions;
use wyd_db::dsn::Dsn;

const DSN_ENV: &str = "WYD_DB_BOOT_DSN";
const ESPERA_MAXIMA: Duration = Duration::from_secs(10);

fn main() -> ExitCode {
    // `t0` do marco: a primeira instrução do processo depois do carregador.
    let inicio = Instant::now();
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(erro) => {
            eprintln!("não construiu o runtime: {erro}");
            return ExitCode::from(2);
        }
    };
    match runtime.block_on(sondar(inicio)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("{mensagem}");
            ExitCode::from(2)
        }
    }
}

async fn sondar(inicio: Instant) -> Result<(), String> {
    let cru =
        std::env::var(DSN_ENV).map_err(|_| format!("defina {DSN_ENV} com a DSN do PostgreSQL"))?;
    let dsn = Dsn::from_str(&cru).map_err(|erro| format!("DSN inválida em {DSN_ENV}: {erro}"))?;
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(ESPERA_MAXIMA)
        .connect_lazy(dsn.as_str())
        .map_err(|_| format!("não configurou o pool; confira {DSN_ENV}"))?;

    // `t1` do marco: a conexão é estabelecida aqui, porque o pool é lazy.
    let mut conexao = pool
        .acquire()
        .await
        .map_err(|_| format!("não abriu a primeira conexão do pool; confira {DSN_ENV}"))?;
    let micros = inicio.elapsed().as_micros();

    let servidor: String = sqlx::query_scalar("SHOW server_version")
        .fetch_one(&mut *conexao)
        .await
        .map_err(|erro| format!("conexão aberta, mas o servidor não respondeu: {erro}"))?;
    println!(
        "{{\"marco\":\"primeira_conexao_do_pool\",\"boot_us\":{micros},\"servidor\":\"{servidor}\"}}"
    );

    drop(conexao);
    pool.close().await;
    Ok(())
}
