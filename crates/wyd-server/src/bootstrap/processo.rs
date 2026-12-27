//! Ordem de bootstrap do processo `wyd-server`.
//!
//! O processo é um composition root: identidade e endereço, saídas de linha de comando, serviços
//! opcionais por feature flag e, por último, as sondas que mantêm o processo vivo. Cada passo mora
//! no seu módulo — `configuracao` lê o ambiente e responde `--health`/`--hash-senha`; `servicos`
//! sobe as threads de dreno, login, jogo e métricas. Este arquivo só encadeia a ordem.

use std::net::TcpListener;
use std::process::ExitCode;
use std::sync::Arc;

use rustls::ServerConfig;

use crate::adaptador::entrada::http::controle::Controle;
use crate::adaptador::entrada::http::controle_tls as http_controle_tls;
use crate::adaptador::entrada::http::{saude::Prontidao, servir_sondas_em};
use crate::dominio::canal::{
    Canal, FeatureFlags, CANAIS_DA_INSTALACAO, FEATURE_CONTROL, FEATURE_GAME, FEATURE_LOGIN,
    FEATURE_METRICS,
};
use crate::infra::metricas::ServiceMetrics;
use crate::porta::controle::FilaControle;

use super::controle_tls as tls_controle;
use super::prontidao::DependenciasDoProcesso;
use super::{configuracao, contas, persistencia, servicos};

/// Executa o bootstrap inteiro; `Err` carrega o código de saída que o processo devolve.
pub fn subir() -> Result<(), ExitCode> {
    let canal = configuracao::canal_do_ambiente()?;
    let endereco = configuracao::endereco_de_saude(&canal);
    if let Some(sonda) = configuracao::sonda_pedida() {
        return configuracao::sondar(sonda, &endereco);
    }
    if let Some(senha) = configuracao::argumento("--hash-senha") {
        return configuracao::imprimir_hash(&senha);
    }
    let flags = configuracao::flags_do_ambiente();
    let controle_tls = preparar_controle_tls(&flags, &canal)?;
    servicos::subir_delivery(&flags);
    let login = configuracao::login_do_ambiente();
    let credenciais = configuracao::credenciais_do_ambiente();
    let metricas_bind = configuracao::metricas_do_ambiente();
    let game_bind = configuracao::game_do_ambiente();
    let esperados = [FEATURE_LOGIN, FEATURE_GAME, FEATURE_METRICS]
        .into_iter()
        .filter(|flag| flags.is_enabled(flag))
        .count();
    let controle = controle_do_processo(&flags);
    let fila: Arc<dyn FilaControle> = Arc::clone(&controle) as Arc<dyn FilaControle>;
    let persistencia::PersistenciaDoProcesso {
        motor,
        sessoes,
        banco,
        npcs,
        catalogo,
    } = match persistencia::preparar_persistencia(&canal, &flags) {
        Ok(par) => par,
        Err(erro) => {
            eprintln!("event=fatal motivo=persistencia_canal erro={erro}");
            return Err(ExitCode::FAILURE);
        }
    };
    let sonda = Arc::new(DependenciasDoProcesso::nova(banco.clone(), motor.clone()));
    let prontidao = Arc::new(Prontidao::com_sonda(esperados, sonda));
    let metricas = Arc::new(ServiceMetrics::new(CANAIS_DA_INSTALACAO));
    let login_efetivo = match contas::preparar(&flags, &login, &credenciais) {
        Ok(()) => servicos::subir_login(
            &flags,
            &login,
            Arc::clone(&prontidao),
            servicos::PersistenciaDoLogin {
                sessoes,
                banco,
                controle: Some(fila),
            },
            Arc::clone(&metricas),
            npcs,
            catalogo,
        )?,
        Err(erro) => {
            eprintln!("{erro}");
            None
        }
    };
    let core_tick = motor.ticks();
    let game_efetivo = servicos::subir_game(&flags, &game_bind, Arc::clone(&prontidao), motor)?;
    let metricas_efetivo = servicos::subir_metricas(
        &flags,
        &metricas_bind,
        Arc::clone(&metricas),
        Arc::clone(&prontidao),
    )?;
    let controle_bind = controle_tls.as_ref().map(|(bind, _, _)| bind.clone());
    if let Some((bind, listener, configuracao)) = controle_tls {
        let controle_servidor = Arc::clone(&controle);
        std::thread::spawn(move || {
            if let Err(erro) =
                http_controle_tls::servir_listener(listener, configuracao, controle_servidor)
            {
                eprintln!("event=fatal motivo=controle_tls endereco={bind} erro={erro}");
            }
        });
    }
    let listener_saude = match TcpListener::bind(&endereco) {
        Ok(listener) => listener,
        Err(erro) => {
            eprintln!(
                "event=fatal motivo=bind group={} channel={} endereco={endereco} erro={erro}",
                canal.group_id(),
                canal.channel()
            );
            return Err(ExitCode::FAILURE);
        }
    };
    let endereco_saude = match listener_saude.local_addr() {
        Ok(addr) => addr.to_string(),
        Err(erro) => {
            eprintln!("event=fatal motivo=local_addr-saude endereco={endereco} erro={erro}");
            return Err(ExitCode::FAILURE);
        }
    };
    let metricas_endereco = metricas_efetivo
        .map(|addr| addr.to_string())
        .unwrap_or(metricas_bind);
    let game_endereco = game_efetivo
        .map(|addr| addr.to_string())
        .unwrap_or(game_bind);
    let login_endereco = login_efetivo
        .map(|addr| addr.to_string())
        .unwrap_or_else(|| login.bind.clone());
    anunciar_inicio(
        &canal,
        &EnderecosDoInicio {
            saude: &endereco_saude,
            controle: controle_bind.as_deref(),
            metricas: &metricas_endereco,
            game: &game_endereco,
            login: &login_endereco,
            contas: &login.contas,
        },
        core_tick,
    );
    servir_sondas_em(
        listener_saude,
        prontidao,
        vec![0; CANAIS_DA_INSTALACAO],
        metricas,
    )
}

type ControleTlsPronto = (String, TcpListener, Arc<ServerConfig>);

/// Valida material TLS e reserva o bind do controle quando a feature `control` está ligada.
fn preparar_controle_tls(
    flags: &FeatureFlags,
    canal: &Canal,
) -> Result<Option<ControleTlsPronto>, ExitCode> {
    if !flags.is_enabled(FEATURE_CONTROL) {
        return Ok(None);
    }
    let config = tls_controle::do_ambiente(canal).map_err(|erro| {
        eprintln!("event=fatal motivo=controle_tls_config erro={erro}");
        ExitCode::FAILURE
    })?;
    let configuracao =
        http_controle_tls::carregar_configuracao(&config.cert, &config.key, &config.ca).map_err(
            |erro| {
                eprintln!("event=fatal motivo=controle_tls_material erro={erro}");
                ExitCode::FAILURE
            },
        )?;
    let listener = TcpListener::bind(&config.bind).map_err(|erro| {
        eprintln!(
            "event=fatal motivo=bind-controle endereco={} erro={erro}",
            config.bind
        );
        ExitCode::FAILURE
    })?;
    let endereco = match listener.local_addr() {
        Ok(addr) => addr.to_string(),
        Err(erro) => {
            eprintln!(
                "event=fatal motivo=local_addr-controle endereco={} erro={erro}",
                config.bind
            );
            return Err(ExitCode::FAILURE);
        }
    };
    Ok(Some((endereco, listener, configuracao)))
}

/// Controle HTTP só sobe com a flag `control`; desligado, nenhum comando é aceito.
fn controle_do_processo(flags: &FeatureFlags) -> Arc<Controle> {
    if flags.is_enabled(FEATURE_CONTROL) {
        Arc::new(Controle::do_ambiente())
    } else {
        eprintln!("event=info motivo=feature_desligada flag=control");
        Arc::new(Controle::desabilitado())
    }
}

/// Linha única de início, com a identidade do canal e os binds efetivos.
struct EnderecosDoInicio<'a> {
    saude: &'a str,
    controle: Option<&'a str>,
    metricas: &'a str,
    game: &'a str,
    login: &'a str,
    contas: &'a str,
}

fn anunciar_inicio(canal: &Canal, enderecos: &EnderecosDoInicio<'_>, core_tick: u64) {
    println!(
        "event=start modo=eprod-passo0 group={} channel={} bind={} control={} metrics={} game={} login={} contas={} core_tick={core_tick}",
        canal.group_id(),
        canal.channel(),
        enderecos.saude,
        enderecos.controle.unwrap_or("off"),
        enderecos.metricas,
        enderecos.game,
        enderecos.login,
        enderecos.contas
    );
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn flag_control_desligada_fecha_o_controle_do_processo() {
        let flags = FeatureFlags::with_tokens(&["-control"]);
        assert!(!controle_do_processo(&flags).habilitado());
    }
}
