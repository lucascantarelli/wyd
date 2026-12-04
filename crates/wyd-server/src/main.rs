//! Composition root mínimo do `wyd-server`.
//!
//! Um processo = um canal (`LSRV-01`/`LSRV-02`). O processo lê
//! `WYD_SERVER_GROUP_ID` e `WYD_SERVER_CHANNEL` e abre as sondas no bind
//! `WYD_SERVER_HEALTH_BIND`; o Compose sobe dois containers com a mesma imagem,
//! cada um com a sua identidade e o seu endereço. `EPROD`, protocolo e ECAP não
//! estão implementados: este binário ainda não fala com o cliente do jogo.

use std::env;
use std::process::ExitCode;
use std::sync::Arc;

use wyd_server::channel::{Canal, CANAIS_DA_INSTALACAO};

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
        "event=start modo=esqueleto group={} channel={} bind={endereco} metrics={metrics_endereco}",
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
