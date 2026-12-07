//! Composition root mínimo do `wyd-server`.
//!
//! Um processo = um canal (`LSRV-01`/`LSRV-02`). O processo lê
//! `WYD_SERVER_GROUP_ID` e `WYD_SERVER_CHANNEL` e abre as sondas no bind
//! `WYD_SERVER_HEALTH_BIND`; o Compose sobe dois containers com a mesma imagem,
//! cada um com a sua identidade e o seu endereço.
//!
//! O login CPSock da etapa 0 do `EPROD` sobe no bind `WYD_SERVER_CPSOCK_BIND`
//! (padrão `127.0.0.1:8281`, a porta que o cliente 7662 disca) e autentica contra
//! `WYD_SERVER_ACCOUNTS` (arquivo `login:hash-argon2id`; padrão
//! `crates/wyd-server/contas.dev`, relativo à raiz do repositório).
//! `--hash-senha <senha>` imprime o hash para esse arquivo e encerra.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use wyd_server::channel::{Canal, CANAIS_DA_INSTALACAO};
use wyd_server::login::contas::Contas;

fn main() -> ExitCode {
    let canal = match Canal::do_ambiente() {
        Ok(canal) => canal,
        Err(erro) => {
            eprintln!("event=fatal motivo=canal_invalido erro={erro}");
            return ExitCode::FAILURE;
        }
    };
    let endereco = env::var("WYD_SERVER_HEALTH_BIND").unwrap_or_else(|_| canal.bind_padrao());
    // `--health` é a sonda do `HEALTHCHECK` do container: consulta o próprio processo
    // e encerra com 0/1, sem depender de `curl` na imagem. Quando o bind é
    // `0.0.0.0`, a conexão de destino usa `127.0.0.1` (não se conecta a `0.0.0.0`).
    if env::args().any(|argumento| argumento == "--health") {
        return match wyd_server::health::sondar(&wyd_server::health::alvo_sonda(&endereco)) {
            Ok(true) => ExitCode::SUCCESS,
            _ => ExitCode::FAILURE,
        };
    }
    if let Some(senha) = argumento("--hash-senha") {
        return match wyd_server::login::contas::hash_de_senha(&senha) {
            Ok(hash) => {
                println!("{hash}");
                ExitCode::SUCCESS
            }
            Err(erro) => {
                eprintln!("event=fatal motivo=hash erro={erro}");
                ExitCode::FAILURE
            }
        };
    }
    let flags = wyd_server::feature_flags::FeatureFlags::from_env();
    if flags.is_enabled(wyd_server::feature_flags::FEATURE_DELIVERY) {
        match wyd_server::delivery::Config::do_ambiente() {
            Some(config) => {
                std::thread::spawn(move || {
                    let runtime = match tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                    {
                        Ok(runtime) => runtime,
                        Err(erro) => {
                            eprintln!("event=fatal motivo=runtime-delivery erro={erro}");
                            return;
                        }
                    };
                    runtime.block_on(async move {
                        match wyd_server::delivery::Dreno::conectar(&config).await {
                            Ok(dreno) => {
                                let (parar, receptor) = tokio::sync::watch::channel(false);
                                tokio::spawn(wyd_server::lifecycle::aguardar_ctrl_c(parar));
                                eprintln!(
                                    "event=delivery_inicio intervalo_ms={} lote={}",
                                    config.intervalo.as_millis(),
                                    config.lote
                                );
                                dreno.servir(config.intervalo, receptor).await;
                            }
                            Err(erro) => {
                                eprintln!("event=fatal motivo=delivery_conexao erro={erro}")
                            }
                        }
                    });
                });
            }
            None => eprintln!(
                "event=info motivo=delivery_sem_dsn variavel={}",
                wyd_server::delivery::DSN_ENV
            ),
        }
    } else {
        eprintln!("event=info motivo=feature_desligada flag=delivery")
    }
    let cpsock =
        env::var("WYD_SERVER_CPSOCK_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8281"));
    let contas = env::var("WYD_SERVER_ACCOUNTS")
        .unwrap_or_else(|_| String::from("crates/wyd-server/contas.dev"));
    if flags.is_enabled(wyd_server::feature_flags::FEATURE_LOGIN) {
        match Contas::de_arquivo(&PathBuf::from(&contas)) {
            Ok(fonte) => {
                let fonte = Arc::new(fonte);
                let bind = cpsock.clone();
                std::thread::spawn(move || {
                    if let Err(erro) = wyd_server::login::servir(&bind, fonte) {
                        eprintln!("event=fatal motivo=bind-login endereco={bind} erro={erro}");
                    }
                });
            }
            // Sem fonte de contas o login não sobe: recusar todo mundo seria pior que o erro claro.
            Err(erro) => {
                eprintln!(
                    "event=fatal motivo=contas arquivo={contas} erro={erro}; login nao publicado"
                )
            }
        }
    } else {
        eprintln!("event=info motivo=feature_desligada flag=login")
    }
    let metrics_endereco =
        env::var("WYD_SERVER_METRICS_BIND").unwrap_or_else(|_| String::from("127.0.0.1:9898"));
    let controle = Arc::new(wyd_server::control::Controle::do_ambiente());
    let game_bind =
        env::var("WYD_SERVER_GAME_BIND").unwrap_or_else(|_| String::from("127.0.0.1:7200"));
    let game_para_log = game_bind.clone();
    if flags.is_enabled(wyd_server::feature_flags::FEATURE_GAME) {
        std::thread::spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(erro) => {
                    eprintln!("event=fatal motivo=runtime erro={erro}");
                    return;
                }
            };
            runtime.block_on(async move {
                let listener = match tokio::net::TcpListener::bind(&game_para_log).await {
                    Ok(listener) => listener,
                    Err(erro) => {
                        eprintln!(
                            "event=fatal motivo=bind-game endereco={game_para_log} erro={erro}"
                        );
                        return;
                    }
                };
                let fila = match wyd_server::composition::FilaEntrega::nova(1024) {
                    Ok(fila) => Arc::new(fila),
                    Err(erro) => {
                        eprintln!("event=fatal motivo=fila erro={erro}");
                        return;
                    }
                };
                let (parar, receptor) = tokio::sync::watch::channel(false);
                tokio::spawn(wyd_server::lifecycle::aguardar_ctrl_c(parar));
                match wyd_server::composition::executar_em(listener, fila, receptor).await {
                    Ok(resumo) => println!(
                        "event=shutdown conexoes={} drenados={}",
                        resumo.conexoes, resumo.drenados
                    ),
                    Err(erro) => eprintln!("event=fatal motivo=composicao erro={erro}"),
                }
            });
        });
    } else {
        eprintln!("event=info motivo=feature_desligada flag=game")
    }
    let metricas = Arc::new(wyd_server::metrics::ServiceMetrics::new(
        CANAIS_DA_INSTALACAO,
    ));
    let metricas_thread = Arc::clone(&metricas);
    let metricas_bind = metrics_endereco.clone();
    if flags.is_enabled(wyd_server::feature_flags::FEATURE_METRICS) {
        std::thread::spawn(move || {
            if let Err(erro) = wyd_server::metrics::serve(&metricas_bind, metricas_thread) {
                eprintln!("event=fatal motivo=bind-metrics endereco={metricas_bind} erro={erro}");
            }
        });
    } else {
        eprintln!("event=info motivo=feature_desligada flag=metrics")
    }
    println!(
        "event=start modo=eprod-passo0 group={} channel={} bind={endereco} metrics={metrics_endereco} login={cpsock} contas={contas}",
        canal.group_id(),
        canal.channel()
    );
    if let Err(erro) = wyd_server::health::servir_com_controle(
        &endereco,
        true,
        vec![0; CANAIS_DA_INSTALACAO],
        controle,
    ) {
        eprintln!(
            "event=fatal motivo=bind group={} channel={} endereco={endereco} erro={erro}",
            canal.group_id(),
            canal.channel()
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Valor de `--flag <valor>` nos argumentos do processo.
fn argumento(flag: &str) -> Option<String> {
    let mut args = env::args().skip(1);
    while let Some(argumento) = args.next() {
        if argumento == flag {
            return args.next();
        }
    }
    None
}
