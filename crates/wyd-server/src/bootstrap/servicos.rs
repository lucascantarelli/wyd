//! Serviços que sobem em threads próprias antes das sondas, cada um atrás da sua feature flag.
//!
//! Nenhum deles bloqueia o processo: falha de bind ou de conexão vira linha `event=fatal` e a
//! thread termina, deixando as sondas no ar — é o comportamento que o Compose espera.

use std::{net::SocketAddr, path::PathBuf, process::ExitCode, sync::Arc};

use crate::adaptador::entrada::cpsock;
use crate::adaptador::entrada::http::{metricas as http_metricas, saude::Prontidao};
use crate::adaptador::saida::arquivo::Contas;
use crate::adaptador::saida::postgres::checkpoint::CheckpointPostgres;
use crate::adaptador::saida::postgres::contas::ContasComPin;
use crate::adaptador::saida::postgres::sessao::{url_do_ambiente, SessaoPostgres};
use crate::adaptador::saida::postgres::{Config as DeliveryConfig, Dreno, DSN_ENV};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::bootstrap::presenca::PresencaDoCanal;
use crate::dominio::canal::{
    Canal, FeatureFlags, FEATURE_DELIVERY, FEATURE_GAME, FEATURE_LOGIN, FEATURE_METRICS,
};
use crate::infra::metricas::ServiceMetrics;
use crate::infra::relogio::RelogioDeParedeSistema;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioDePosicoes};
use crate::porta::controle::FilaControle;
use crate::porta::conversa::ConversaNoCanal;
use crate::porta::mundo::PresencaNoMundo;

use super::composicao::{self, MotorDoCanal};
use super::configuracao::{self, Login};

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
/// Sobe o login CPSock quando a flag está ligada, o arquivo de contas abre e a persistência
/// opcional (DSN `WYD_DB_URL_GAME`) conecta.
pub(super) fn subir_login(
    flags: &FeatureFlags,
    login: &Login,
    prontidao: Arc<Prontidao>,
    sessoes: Option<Arc<SessoesDoCanal>>,
    banco: Option<Arc<SessaoPostgres>>,
    controle: Option<Arc<dyn FilaControle>>,
    metricas: Arc<ServiceMetrics>,
) -> Result<Option<SocketAddr>, ExitCode> {
    if !flags.is_enabled(FEATURE_LOGIN) {
        eprintln!("event=info motivo=feature_desligada flag=login");
        return Ok(None);
    }
    match Contas::de_arquivo(&PathBuf::from(&login.contas)) {
        Ok(fonte) => {
            let fonte = ContasComPin::envolver(Arc::new(fonte), banco);
            let listener = match std::net::TcpListener::bind(&login.bind) {
                Ok(listener) => listener,
                Err(erro) => {
                    eprintln!(
                        "event=fatal motivo=bind-login endereco={} erro={erro}",
                        login.bind
                    );
                    return Ok(None);
                }
            };
            let endereco = listener.local_addr().map_err(|erro| {
                eprintln!(
                    "event=fatal motivo=local_addr-login endereco={} erro={erro}",
                    login.bind
                );
                ExitCode::FAILURE
            })?;
            let rede = match cpsock::RedeCpsock::medido(metricas.rede()) {
                Ok(rede) => rede,
                Err(erro) => {
                    eprintln!("event=fatal motivo=rede-login erro={erro}");
                    return Ok(None);
                }
            };
            let bind = login.bind.clone();
            prontidao.marcar();
            std::thread::spawn(move || {
                if let Err(erro) =
                    cpsock::servir_listener_com_rede(listener, fonte, sessoes, controle, rede)
                {
                    eprintln!("event=fatal motivo=bind-login endereco={bind} erro={erro}");
                }
            });
            Ok(Some(endereco))
        }
        Err(erro) => {
            eprintln!(
                "event=fatal motivo=contas arquivo={} erro={erro}; login nao publicado",
                login.contas
            );
            Ok(None)
        }
    }
}
/// Prepara a persistência do canal: sem DSN o motor usa adaptadores em memória; com DSN, o
/// pool é compartilhado entre sessão, checkpoint e a sonda de prontidão, criado sem abrir TCP
/// no boot.
pub(super) struct PersistenciaDoProcesso {
    pub(super) motor: MotorDoCanal,
    pub(super) sessoes: Option<Arc<SessoesDoCanal>>,
    pub(super) banco: Option<Arc<SessaoPostgres>>,
}

pub(super) fn preparar_persistencia(canal: &Canal) -> Result<PersistenciaDoProcesso, String> {
    let montada = montar_persistencia(canal, url_do_ambiente().as_deref())?;
    Ok(PersistenciaDoProcesso {
        motor: montada.motor,
        sessoes: montada.sessoes,
        banco: montada.adaptador,
    })
}

struct PersistenciaMontada {
    motor: MotorDoCanal,
    sessoes: Option<Arc<SessoesDoCanal>>,
    adaptador: Option<Arc<SessaoPostgres>>,
    #[cfg(test)]
    checkpoint: Option<CheckpointPostgres>,
}

fn montar_persistencia(canal: &Canal, url: Option<&str>) -> Result<PersistenciaMontada, String> {
    let Some(url) = url else {
        return Ok(PersistenciaMontada {
            motor: MotorDoCanal::do_canal(canal),
            sessoes: None,
            adaptador: None,
            #[cfg(test)]
            checkpoint: None,
        });
    };
    let adaptador = Arc::new(SessaoPostgres::abrir(url)?);
    let banco = Some(Arc::clone(&adaptador));
    let checkpoint = CheckpointPostgres::nova(Arc::clone(&adaptador));
    #[cfg(test)]
    let checkpoint_teste = Some(checkpoint.clone());
    let relatorio: Arc<dyn RelatorioDePosicoes> = Arc::new(checkpoint.clone());
    let motor = MotorDoCanal::com_persistencia(canal, checkpoint.clone());
    let checkpoint_motor: Arc<dyn CheckpointDeSessao> = Arc::new(motor.clone());
    let presenca: Arc<dyn PresencaNoMundo> =
        Arc::new(PresencaDoCanal::nova(motor.clone(), checkpoint));
    let conversa: Arc<dyn ConversaNoCanal> = Arc::new(cpsock::CentralDeConversa::nova());
    let sessoes = Arc::new(
        SessoesDoCanal::com_checkpoint_e_relatorio(adaptador, *canal, checkpoint_motor, relatorio)
            .com_mundo(presenca)
            .com_conversa(conversa)
            .com_chave_de_troca(configuracao::chave_de_troca_do_ambiente())
            .com_papel_sobrescrito(configuracao::papel_sobrescrito_do_ambiente())
            .com_relogio(Arc::new(RelogioDeParedeSistema)),
    );
    Ok(PersistenciaMontada {
        motor,
        sessoes: Some(sessoes),
        adaptador: banco,
        #[cfg(test)]
        checkpoint: checkpoint_teste,
    })
}

/// Sobe o canal de jogo quando a flag está ligada; o bind é reservado antes de marcar prontidão.
pub(super) fn subir_game(
    flags: &FeatureFlags,
    bind: &str,
    prontidao: Arc<Prontidao>,
    motor: MotorDoCanal,
) -> Result<Option<SocketAddr>, ExitCode> {
    if !flags.is_enabled(FEATURE_GAME) {
        eprintln!("event=info motivo=feature_desligada flag=game");
        return Ok(None);
    }
    let listener = match std::net::TcpListener::bind(bind) {
        Ok(listener) => listener,
        Err(erro) => {
            eprintln!("event=fatal motivo=bind-game endereco={bind} erro={erro}");
            return Ok(None);
        }
    };
    if let Err(erro) = listener.set_nonblocking(true) {
        eprintln!("event=fatal motivo=bind-game endereco={bind} erro={erro}");
        return Ok(None);
    }
    let endereco = listener.local_addr().map_err(|erro| {
        eprintln!("event=fatal motivo=local_addr-game endereco={bind} erro={erro}");
        ExitCode::FAILURE
    })?;
    prontidao.marcar();
    std::thread::spawn(move || servir_game(listener, motor));
    Ok(Some(endereco))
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
) -> Result<Option<SocketAddr>, ExitCode> {
    if !flags.is_enabled(FEATURE_METRICS) {
        eprintln!("event=info motivo=feature_desligada flag=metrics");
        return Ok(None);
    }
    let listener = match std::net::TcpListener::bind(bind) {
        Ok(listener) => listener,
        Err(erro) => {
            eprintln!("event=fatal motivo=bind-metrics endereco={bind} erro={erro}");
            return Ok(None);
        }
    };
    let endereco = listener.local_addr().map_err(|erro| {
        eprintln!("event=fatal motivo=local_addr-metrics endereco={bind} erro={erro}");
        ExitCode::FAILURE
    })?;
    prontidao.marcar();
    let bind = bind.to_owned();
    std::thread::spawn(move || {
        if let Err(erro) = http_metricas::serve_listener(listener, metricas) {
            eprintln!("event=fatal motivo=bind-metrics endereco={bind} erro={erro}");
        }
    });
    Ok(Some(endereco))
}

#[cfg(test)]
mod testes;
