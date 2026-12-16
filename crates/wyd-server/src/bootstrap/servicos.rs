//! Serviços que sobem em threads próprias antes das sondas, cada um atrás da sua feature flag.
//!
//! Nenhum deles bloqueia o processo: falha de bind ou de conexão vira linha `event=fatal` e a
//! thread termina, deixando as sondas no ar — é o comportamento que o Compose espera.

use std::path::PathBuf;
use std::sync::Arc;

use crate::adaptador::entrada::cpsock;
use crate::adaptador::entrada::http::{metricas as http_metricas, saude::Prontidao};
use crate::adaptador::saida::arquivo::Contas;
use crate::adaptador::saida::postgres::checkpoint::CheckpointPostgres;
use crate::adaptador::saida::postgres::sessao::{url_do_ambiente, SessaoPostgres};
use crate::adaptador::saida::postgres::{Config as DeliveryConfig, Dreno, DSN_ENV};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::{
    Canal, FeatureFlags, FEATURE_DELIVERY, FEATURE_GAME, FEATURE_LOGIN, FEATURE_METRICS,
};
use crate::infra::metricas::ServiceMetrics;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioDePosicoes};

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

/// Sobe o login CPSock quando a flag está ligada, o arquivo de contas abre e a persistência
/// opcional (DSN `WYD_DB_URL_GAME`) conecta.
pub(super) fn subir_login(
    flags: &FeatureFlags,
    login: &Login,
    prontidao: Arc<Prontidao>,
    sessoes: Option<Arc<SessoesDoCanal>>,
) {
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
                if let Err(erro) = cpsock::servir_listener(listener, fonte, sessoes) {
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

/// Prepara a persistência do canal: sem DSN o motor usa adaptadores em memória; com DSN, o
/// pool é compartilhado entre sessão e checkpoint e criado sem abrir TCP no boot.
pub(super) fn preparar_persistencia(
    canal: &Canal,
) -> Result<(MotorDoCanal, Option<Arc<SessoesDoCanal>>), String> {
    let montada = montar_persistencia(canal, url_do_ambiente().as_deref())?;
    Ok((montada.motor, montada.sessoes))
}

struct PersistenciaMontada {
    motor: MotorDoCanal,
    sessoes: Option<Arc<SessoesDoCanal>>,
    #[cfg(test)]
    adaptador: Option<Arc<SessaoPostgres>>,
    #[cfg(test)]
    checkpoint: Option<CheckpointPostgres>,
}

fn montar_persistencia(canal: &Canal, url: Option<&str>) -> Result<PersistenciaMontada, String> {
    let Some(url) = url else {
        return Ok(PersistenciaMontada {
            motor: MotorDoCanal::do_canal(canal),
            sessoes: None,
            #[cfg(test)]
            adaptador: None,
            #[cfg(test)]
            checkpoint: None,
        });
    };
    let adaptador = Arc::new(SessaoPostgres::abrir(url)?);
    let checkpoint = CheckpointPostgres::nova(Arc::clone(&adaptador));
    #[cfg(test)]
    let (adaptador_teste, checkpoint_teste) =
        (Some(Arc::clone(&adaptador)), Some(checkpoint.clone()));
    let relatorio: Arc<dyn RelatorioDePosicoes> = Arc::new(checkpoint.clone());
    let motor = MotorDoCanal::com_persistencia(canal, checkpoint);
    let checkpoint_motor: Arc<dyn CheckpointDeSessao> = Arc::new(motor.clone());
    let sessoes = Arc::new(SessoesDoCanal::com_checkpoint_e_relatorio(
        adaptador,
        *canal,
        checkpoint_motor,
        relatorio,
    ));
    Ok(PersistenciaMontada {
        motor,
        sessoes: Some(sessoes),
        #[cfg(test)]
        adaptador: adaptador_teste,
        #[cfg(test)]
        checkpoint: checkpoint_teste,
    })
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

#[cfg(test)]
mod testes {
    use super::*;
    use crate::aplicacao::sessao_persistida::ErroSessaoPersistida;
    use crate::porta::repositorio_sessao::RepositorioSessao;
    use wyd_core::modelo::atributos::Entidade;
    use wyd_core::modelo::id::SessionId;
    use wyd_core::modelo::sessao::ReleaseReason;
    use wyd_core::porta::persistencia::ErroPersistencia;

    #[test]
    fn bootstrap_usa_checkpoint_real_sobre_o_mesmo_sessao_postgres() {
        let canal = Canal::novo(1, 1).expect("canal");
        let montada = montar_persistencia(&canal, Some("postgres://127.0.0.1:1/wyd"))
            .expect("monta persistência");
        let adaptador = montada.adaptador.expect("adaptador de produção");
        let checkpoint = montada.checkpoint.expect("checkpoint de produção");
        assert!(checkpoint.compartilha_sessao(&adaptador));
        let sessoes = montada.sessoes.expect("sessões de produção");
        assert!(sessoes.tem_relatorio());
        let repo_concreto = Arc::clone(&adaptador);
        let repo: Arc<dyn RepositorioSessao> = repo_concreto;
        assert!(sessoes.usa_repositorio(&repo));
        let sem_dsn = montar_persistencia(&canal, None).expect("sem DSN monta memória");
        assert!(sem_dsn.sessoes.is_none());
        assert!(sem_dsn.adaptador.is_none());
        let id = montada.motor.spawn(Entidade::default());
        let erro = sessoes
            .liberar_sessao(SessionId::novo(1), ReleaseReason::Disconnect)
            .expect_err("checkpoint real recusa entidade sem vínculo");
        match erro {
            ErroSessaoPersistida::Checkpoint(falhas) => {
                assert_eq!(falhas.len(), 1);
                assert_eq!(falhas[0].entidade, id);
                assert!(matches!(
                    &falhas[0].motivo,
                    ErroPersistencia::Invalida(m) if m.contains("sem personagem vinculado")
                ));
            }
            outro => panic!("esperado Checkpoint real, veio {outro:?}"),
        }
    }
}
