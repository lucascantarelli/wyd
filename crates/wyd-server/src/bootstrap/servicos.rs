//! Serviços que sobem em threads próprias antes das sondas, cada um atrás da sua feature flag.
//!
//! Nenhum deles bloqueia o processo: falha de bind ou de conexão vira linha `event=fatal` e a
//! thread termina, deixando as sondas no ar — é o comportamento que o Compose espera.

use std::path::PathBuf;
use std::sync::Arc;

use crate::adaptador::entrada::cpsock;
use crate::adaptador::entrada::http::{metricas as http_metricas, saude::Prontidao};
use crate::adaptador::saida::arquivo::Contas;
use crate::adaptador::saida::postgres::{Config as DeliveryConfig, Dreno, DSN_ENV};
use crate::dominio::canal::{
    FeatureFlags, FEATURE_DELIVERY, FEATURE_GAME, FEATURE_LOGIN, FEATURE_METRICS,
};
use crate::infra::metricas::ServiceMetrics;

use super::composicao::{self, MotorDoCanal};
use super::configuracao::Login;

/// Sobe o dreno de `ops.delivery_queue` quando a flag está ligada e há DSN configurada.
pub(super) fn subir_delivery(flags: &FeatureFlags) {
    if !flags.is_enabled(FEATURE_DELIVERY) {
        eprintln!("event=info motivo=feature_desligada flag=delivery");
        return;
    }
    let Some(config) = DeliveryConfig::do_ambiente() else {
        eprintln!("event=info motivo=delivery_sem_dsn variavel={DSN_ENV}");
        return;
    };
    std::thread::spawn(move || drenar(config));
}

/// Runtime próprio do dreno: uma thread, uma conexão, o intervalo e o lote do ambiente.
fn drenar(config: DeliveryConfig) {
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
        match Dreno::conectar(&config).await {
            Ok(dreno) => {
                let (parar, receptor) = tokio::sync::watch::channel(false);
                tokio::spawn(crate::lifecycle::aguardar_ctrl_c(parar));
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
pub(super) fn subir_login(flags: &FeatureFlags, login: &Login, prontidao: Arc<Prontidao>) {
    if !flags.is_enabled(FEATURE_LOGIN) {
        eprintln!("event=info motivo=feature_desligada flag=login");
        return;
    }
    match Contas::de_arquivo(&PathBuf::from(&login.contas)) {
        Ok(fonte) => {
            let fonte = Arc::new(fonte);
            let listener = match std::net::TcpListener::bind(&login.bind) {
                Ok(listener) => listener,
                Err(erro) => {
                    eprintln!(
                        "event=fatal motivo=bind-login endereco={} erro={erro}",
                        login.bind
                    );
                    return;
                }
            };
            let bind = login.bind.clone();
            prontidao.marcar();
            std::thread::spawn(move || {
                if let Err(erro) = cpsock::servir_listener(listener, fonte) {
                    eprintln!("event=fatal motivo=bind-login endereco={bind} erro={erro}");
                }
            });
        }
        Err(erro) => {
            eprintln!(
                "event=fatal motivo=contas arquivo={} erro={erro}; login nao publicado",
                login.contas
            )
        }
    }
}

/// Sobe o canal de jogo quando a flag está ligada; o bind é reservado antes de marcar prontidão.
pub(super) fn subir_game(
    flags: &FeatureFlags,
    bind: String,
    prontidao: Arc<Prontidao>,
    motor: MotorDoCanal,
) {
    if !flags.is_enabled(FEATURE_GAME) {
        eprintln!("event=info motivo=feature_desligada flag=game");
        return;
    }
    let listener = match std::net::TcpListener::bind(&bind) {
        Ok(listener) => listener,
        Err(erro) => {
            eprintln!("event=fatal motivo=bind-game endereco={bind} erro={erro}");
            return;
        }
    };
    if let Err(erro) = listener.set_nonblocking(true) {
        eprintln!("event=fatal motivo=bind-game endereco={bind} erro={erro}");
        return;
    }
    prontidao.marcar();
    std::thread::spawn(move || servir_game(listener, motor));
}

/// Runtime multi-thread do jogo: fila de entrega, sinal de parada e o loop de composição.
fn servir_game(listener: std::net::TcpListener, motor: MotorDoCanal) {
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
        let listener = match tokio::net::TcpListener::from_std(listener) {
            Ok(listener) => listener,
            Err(erro) => {
                eprintln!("event=fatal motivo=game-listener erro={erro}");
                return;
            }
        };
        let fila = match composicao::FilaEntrega::nova(1024) {
            Ok(fila) => Arc::new(fila),
            Err(erro) => {
                eprintln!("event=fatal motivo=fila erro={erro}");
                return;
            }
        };
        let (parar, receptor) = tokio::sync::watch::channel(false);
        tokio::spawn(crate::lifecycle::aguardar_ctrl_c(parar));
        match composicao::executar_em(listener, fila, motor, receptor).await {
            Ok(resumo) => println!(
                "event=shutdown conexoes={} drenados={} ticks={}",
                resumo.conexoes, resumo.drenados, resumo.ticks
            ),
            Err(erro) => eprintln!("event=fatal motivo=composicao erro={erro}"),
        }
    });
}

/// Sobe o servidor de métricas Prometheus quando a flag está ligada.
pub(super) fn subir_metricas(
    flags: &FeatureFlags,
    bind: &str,
    metricas: Arc<ServiceMetrics>,
    prontidao: Arc<Prontidao>,
) {
    if !flags.is_enabled(FEATURE_METRICS) {
        eprintln!("event=info motivo=feature_desligada flag=metrics");
        return;
    }
    let listener = match std::net::TcpListener::bind(bind) {
        Ok(listener) => listener,
        Err(erro) => {
            eprintln!("event=fatal motivo=bind-metrics endereco={bind} erro={erro}");
            return;
        }
    };
    prontidao.marcar();
    let bind = bind.to_owned();
    std::thread::spawn(move || {
        if let Err(erro) = http_metricas::serve_listener(listener, metricas) {
            eprintln!("event=fatal motivo=bind-metrics endereco={bind} erro={erro}");
        }
    });
}
