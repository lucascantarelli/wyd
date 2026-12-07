//! Sonda de boot do `wyd-db` — `CAP-39` / `RNF-DB-005`.
//!
//! Marco declarado no registro da medição
//! (`planejamento-0.1.0/wyd-db/specs/alvos/sistema-pg.md` §2):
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
//!
//! ## Modo de fases (`WYD_DB_BOOT_FASES=1`)
//!
//! Decompõe o mesmo `boot_us` sem mudar o marco padrão: constrói o runtime e mede (a) a resolução de
//! nome, (b) um TCP cru até o mesmo host:porta — uma conexão que não fala o protocolo do PostgreSQL —,
//! (c) o `acquire()` do pool, e emite `{"marco":"fases", ...}` com `runtime_us`, `preparo_us`,
//! `dns_us`, `tcp_us`, `montagem_us`, `conexao_us`, `boot_us` e `servidor`. O TLS não é uma fase própria: o cliente o negocia dentro do
//! `acquire()`, e a atribuição dele sai da comparação entre DSNs (`sslmode=prefer` contra
//! `sslmode=disable`), rodando a sonda duas vezes.

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process::ExitCode;
use std::str::FromStr;
use std::time::{Duration, Instant};

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use wyd_db::dsn::Dsn;

const DSN_ENV: &str = "WYD_DB_BOOT_DSN";
const FASES_ENV: &str = "WYD_DB_BOOT_FASES";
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
    let runtime_us = inicio.elapsed().as_micros();
    let resultado = if std::env::var_os(FASES_ENV).is_some() {
        runtime.block_on(medir_fases(inicio, runtime_us))
    } else {
        runtime.block_on(sondar(inicio))
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("{mensagem}");
            ExitCode::from(2)
        }
    }
}

/// Modo de fases: o mesmo `boot_us`, com as parcelas separadas. Não substitui o marco padrão.
async fn medir_fases(inicio: Instant, runtime_us: u128) -> Result<(), String> {
    let antes_do_preparo = Instant::now();
    let cru =
        std::env::var(DSN_ENV).map_err(|_| format!("defina {DSN_ENV} com a DSN do PostgreSQL"))?;
    let dsn = Dsn::from_str(&cru).map_err(|erro| format!("DSN inválida em {DSN_ENV}: {erro}"))?;
    let opcoes = PgConnectOptions::from_str(dsn.as_str())
        .map_err(|erro| format!("DSN inválida em {DSN_ENV}: {erro}"))?;
    let host = opcoes
        .get_host()
        .split(',')
        .next()
        .unwrap_or_default()
        .to_owned();
    let preparo_us = antes_do_preparo.elapsed().as_micros();
    let (dns_us, tcp_us) = abrir_tcp(&host, opcoes.get_port())?;
    let fim_da_sonda = Instant::now();

    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(ESPERA_MAXIMA)
        .connect_lazy(dsn.as_str())
        .map_err(|_| format!("não configurou o pool; confira {DSN_ENV}"))?;
    // A conexão completa: TCP de novo, negociação de TLS e startup/autenticação.
    let antes_da_conexao = Instant::now();
    let montagem_us = antes_da_conexao.duration_since(fim_da_sonda).as_micros();
    let mut conexao = pool
        .acquire()
        .await
        .map_err(|_| format!("não abriu a primeira conexão do pool; confira {DSN_ENV}"))?;
    let conexao_us = antes_da_conexao.elapsed().as_micros();
    let boot_us = inicio.elapsed().as_micros();

    let servidor: String = sqlx::query_scalar("SHOW server_version")
        .fetch_one(&mut *conexao)
        .await
        .map_err(|erro| format!("conexão aberta, mas o servidor não respondeu: {erro}"))?;
    println!(
        "{{\"marco\":\"fases\",\"runtime_us\":{runtime_us},\"preparo_us\":{preparo_us},\"dns_us\":{dns_us},\"tcp_us\":{tcp_us},\"montagem_us\":{montagem_us},\"conexao_us\":{conexao_us},\"boot_us\":{boot_us},\"servidor\":\"{servidor}\"}}"
    );

    drop(conexao);
    pool.close().await;
    Ok(())
}

/// Resolve `host:porta` e abre um TCP cru até o primeiro endereço que aceitar. Devolve
/// `(resolucao_us, tcp_us)`; o nome pode resolver para mais de um endereço (`localhost` no Windows
/// alterna IPv6 e IPv4), e a tentativa que falha entra no tempo de TCP.
fn abrir_tcp(host: &str, porta: u16) -> Result<(u128, u128), String> {
    let antes_da_resolucao = Instant::now();
    let enderecos: Vec<SocketAddr> = (host, porta)
        .to_socket_addrs()
        .map_err(|erro| format!("não resolveu {host}:{porta}: {erro}"))?
        .collect();
    let resolucao_us = antes_da_resolucao.elapsed().as_micros();

    let antes_do_tcp = Instant::now();
    let mut ultima_falha = String::from("nenhum endereço resolvido");
    for endereco in enderecos {
        match TcpStream::connect_timeout(&endereco, ESPERA_MAXIMA) {
            Ok(fluxo) => {
                drop(fluxo);
                return Ok((resolucao_us, antes_do_tcp.elapsed().as_micros()));
            }
            Err(erro) => ultima_falha = format!("{endereco}: {erro}"),
        }
    }
    Err(format!("não abriu TCP em {host}:{porta} ({ultima_falha})"))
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
