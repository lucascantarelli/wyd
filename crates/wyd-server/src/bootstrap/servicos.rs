//! Serviços que sobem em threads próprias antes das sondas, cada um atrás da sua feature flag.
//!
//! Nenhum deles bloqueia o processo: falha de bind ou de conexão vira linha `event=fatal` e a
//! thread termina, deixando as sondas no ar — é o comportamento que o Compose espera.

use std::path::PathBuf;
use std::sync::Arc;

use wyd_server::delivery;
use wyd_server::feature_flags::{
    FeatureFlags, FEATURE_DELIVERY, FEATURE_GAME, FEATURE_LOGIN, FEATURE_METRICS,
};
use wyd_server::login::contas::Contas;
use wyd_server::metrics::ServiceMetrics;

use super::sondas::Login;

/// Sobe o dreno de `ops.delivery_queue` quando a flag está ligada e há DSN configurada.
pub(super) fn subir_delivery(flags: &FeatureFlags) {
    if !flags.is_enabled(FEATURE_DELIVERY) {
        eprintln!("event=info motivo=feature_desligada flag=delivery");
        return;
    }
    let Some(config) = delivery::Config::do_ambiente() else {
        eprintln!(
            "event=info motivo=delivery_sem_dsn variavel={}",
            delivery::DSN_ENV
        );
        return;
    };
    std::thread::spawn(move || drenar(config));
}

/// Runtime próprio do dreno: uma thread, uma conexão, o intervalo e o lote do ambiente.
fn drenar(config: delivery::Config) {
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
        match delivery::Dreno::conectar(&config).await {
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
            Err(erro) => eprintln!("event=fatal motivo=delivery_conexao erro={erro}"),
        }
    });
}

/// Sobe o login CPSock quando a flag está ligada e o arquivo de contas abre.
pub(super) fn subir_login(flags: &FeatureFlags, login: &Login) {
    if !flags.is_enabled(FEATURE_LOGIN) {
        eprintln!("event=info motivo=feature_desligada flag=login");
        return;
    }
    match Contas::de_arquivo(&PathBuf::from(&login.contas)) {
        Ok(fonte) => {
            let fonte = Arc::new(fonte);
            let bind = login.bind.clone();
            std::thread::spawn(move || {
                if let Err(erro) = wyd_server::login::servir(&bind, fonte) {
                    eprintln!("event=fatal motivo=bind-login endereco={bind} erro={erro}");
                }
            });
        }
        // Sem fonte de contas o login não sobe: recusar todo mundo seria pior que o erro claro.
        Err(erro) => {
            eprintln!(
                "event=fatal motivo=contas arquivo={} erro={erro}; login nao publicado",
                login.contas
            )
        }
    }
}

/// Sobe o canal de jogo quando a flag está ligada; o bind e a fila são resolvidos na thread.
pub(super) fn subir_game(flags: &FeatureFlags, bind: String) {
    if !flags.is_enabled(FEATURE_GAME) {
        eprintln!("event=info motivo=feature_desligada flag=game");
        return;
    }
    std::thread::spawn(move || servir_game(bind));
}

/// Runtime multi-thread do jogo: listener, fila de entrega, sinal de parada e o loop de composição.
fn servir_game(bind: String) {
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
        let listener = match tokio::net::TcpListener::bind(&bind).await {
            Ok(listener) => listener,
            Err(erro) => {
                eprintln!("event=fatal motivo=bind-game endereco={bind} erro={erro}");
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
}

/// Sobe o servidor de métricas Prometheus quando a flag está ligada.
pub(super) fn subir_metricas(flags: &FeatureFlags, bind: &str, metricas: Arc<ServiceMetrics>) {
    if !flags.is_enabled(FEATURE_METRICS) {
        eprintln!("event=info motivo=feature_desligada flag=metrics");
        return;
    }
    let bind = bind.to_owned();
    std::thread::spawn(move || {
        if let Err(erro) = wyd_server::metrics::serve(&bind, metricas) {
            eprintln!("event=fatal motivo=bind-metrics endereco={bind} erro={erro}");
        }
    });
}
