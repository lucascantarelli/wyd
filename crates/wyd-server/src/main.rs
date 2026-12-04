//! Composition root mínimo do `wyd-server`.
//!
//! Um processo = um canal (`LSRV-01`/`LSRV-02`). O processo lê
//! `WYD_SERVER_GROUP_ID` e `WYD_SERVER_CHANNEL` e abre as sondas no bind
//! `WYD_SERVER_HEALTH_BIND`; o Compose sobe dois containers com a mesma imagem,
//! cada um com a sua identidade e o seu endereço.
//!
//! O login CPSock da etapa 0 do `EPROD` sobe no bind `WYD_SERVER_CPSOCK_BIND`
//! (padrão `127.0.0.1:8281`, a porta que o cliente 7662 disca) e autentica contra
//! `game.account` no PostgreSQL, pela DSN de `WYD_SERVER_DSN`. **Não há fonte
//! alternativa**: sem DSN, ou com banco inacessível, o login não é publicado
//! (recusar todo mundo com uma lista vazia esconderia o defeito).
//!
//! `--hash-senha <senha>` imprime um hash `argon2id` e encerra.
//! `--seed-conta` cria/rotaciona a conta de desenvolvimento a partir de
//! `WYD_SEED_EMAIL`, `WYD_SEED_SENHA` (portal), `WYD_SEED_LOGIN`, `WYD_SEED_SENHA_JOGO`
//! e `WYD_SEED_PIN` (opcional) — mesmo padrão de ambiente do seed do legado.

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
    let pedido_de_seed = env::args().any(|argumento| argumento == "--seed-conta");
    let dsn = env::var("WYD_SERVER_DSN")
        .ok()
        .filter(|dsn| !dsn.trim().is_empty());
    if dsn.is_none() && pedido_de_seed {
        eprintln!("event=fatal motivo=dsn WYD_SERVER_DSN ausente; seed nao executado");
        return ExitCode::FAILURE;
    }
    // Sem banco o processo continua de pé (sondas e controle), mas **não publica login**: a fonte
    // é única e uma lista vazia esconderia o defeito.
    let fonte = match dsn.as_deref().map(Contas::conectar) {
        Some(Ok(fonte)) => Some(Arc::new(fonte)),
        Some(Err(erro)) => {
            eprintln!("event=fatal motivo=banco erro={erro}; login nao publicado");
            None
        }
        None => {
            eprintln!(
                "event=fatal motivo=dsn WYD_SERVER_DSN ausente; login nao publicado (fonte unica: game.account)"
            );
            None
        }
    };
    if pedido_de_seed {
        let dados = match wyd_server::login::contas::DadosDev::do_ambiente() {
            Ok(dados) => dados,
            Err(erro) => {
                eprintln!("event=fatal motivo=seed_config erro={erro}");
                return ExitCode::FAILURE;
            }
        };
        let Some(fonte) = fonte.as_ref() else {
            eprintln!("event=fatal motivo=banco sem conexao; seed nao executado");
            return ExitCode::FAILURE;
        };
        return match fonte.semear_dev(&dados) {
            Ok(()) => {
                println!(
                    "event=seed result=ok login={} pin={}",
                    dados.login,
                    dados.pin.is_some()
                );
                ExitCode::SUCCESS
            }
            Err(erro) => {
                eprintln!("event=fatal motivo=seed erro={erro}");
                ExitCode::FAILURE
            }
        };
    }
    let cpsock =
        env::var("WYD_SERVER_CPSOCK_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8281"));
    if let Some(fonte) = fonte {
        let bind = cpsock.clone();
        std::thread::spawn(move || {
            if let Err(erro) = wyd_server::login::servir(&bind, fonte) {
                eprintln!("event=fatal motivo=bind-login endereco={bind} erro={erro}");
            }
        });
    }
    let metrics_endereco =
        env::var("WYD_SERVER_METRICS_BIND").unwrap_or_else(|_| String::from("127.0.0.1:9898"));
    let controle = Arc::new(wyd_server::control::Controle::do_ambiente());
    let game_bind =
        env::var("WYD_SERVER_GAME_BIND").unwrap_or_else(|_| String::from("127.0.0.1:7200"));
    let game_para_log = game_bind.clone();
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
                    eprintln!("event=fatal motivo=bind-game endereco={game_para_log} erro={erro}");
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
    let metricas = Arc::new(wyd_server::metrics::ServiceMetrics::new(
        CANAIS_DA_INSTALACAO,
    ));
    let metricas_thread = Arc::clone(&metricas);
    let metricas_bind = metrics_endereco.clone();
    std::thread::spawn(move || {
        if let Err(erro) = wyd_server::metrics::serve(&metricas_bind, metricas_thread) {
            eprintln!("event=fatal motivo=bind-metrics endereco={metricas_bind} erro={erro}");
        }
    });
    println!(
        "event=start modo=eprod-passo0 group={} channel={} bind={endereco} metrics={metrics_endereco} login={cpsock} fonte=game.account",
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
