//! Ordem de bootstrap do processo `wyd-server`.
//!
//! O processo é um composition root: identidade e endereço, saídas de linha de comando, serviços
//! opcionais por feature flag e, por último, as sondas que mantêm o processo vivo. Cada passo mora
//! no seu módulo — `configuracao` lê o ambiente e responde `--health`/`--hash-senha`; `servicos`
//! sobe as threads de dreno, login, jogo e métricas. Este arquivo só encadeia a ordem.

use std::process::ExitCode;
use std::sync::Arc;

use crate::adaptador::entrada::http::controle::Controle;
use crate::adaptador::entrada::http::{saude::Prontidao, servir_com_controle_estado};
use crate::dominio::canal::{
    Canal, FeatureFlags, CANAIS_DA_INSTALACAO, FEATURE_CONTROL, FEATURE_GAME, FEATURE_LOGIN,
    FEATURE_METRICS,
};
use crate::infra::metricas::ServiceMetrics;

use super::{configuracao, contas, servicos};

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
    servicos::subir_delivery(&flags);
    let login = configuracao::login_do_ambiente();
    let credenciais = configuracao::credenciais_do_ambiente();
    let metricas_bind = configuracao::metricas_do_ambiente();
    let game_bind = configuracao::game_do_ambiente();
    let esperados = [FEATURE_LOGIN, FEATURE_GAME, FEATURE_METRICS]
        .into_iter()
        .filter(|flag| flags.is_enabled(flag))
        .count();
    let prontidao = Arc::new(Prontidao::nova(esperados));
    let (motor, sessoes) = match servicos::preparar_persistencia(&canal) {
        Ok(par) => par,
        Err(erro) => {
            eprintln!("event=fatal motivo=persistencia_canal erro={erro}");
            return Err(ExitCode::FAILURE);
        }
    };
    match contas::preparar(&flags, &login, &credenciais) {
        Ok(()) => servicos::subir_login(&flags, &login, Arc::clone(&prontidao), sessoes),
        Err(erro) => eprintln!("{erro}"),
    }
    let core_tick = motor.ticks();
    servicos::subir_game(&flags, game_bind, Arc::clone(&prontidao), motor);
    let metricas = Arc::new(ServiceMetrics::new(CANAIS_DA_INSTALACAO));
    servicos::subir_metricas(
        &flags,
        &metricas_bind,
        Arc::clone(&metricas),
        Arc::clone(&prontidao),
    );
    let controle = controle_do_processo(&flags);
    anunciar_inicio(&canal, &endereco, &metricas_bind, &login, core_tick);
    servir_sondas(&canal, &endereco, controle, prontidao, metricas)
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
fn anunciar_inicio(
    canal: &Canal,
    endereco: &str,
    metricas: &str,
    login: &configuracao::Login,
    core_tick: u64,
) {
    println!(
        "event=start modo=eprod-passo0 group={} channel={} bind={endereco} metrics={metricas} login={} contas={} core_tick={core_tick}",
        canal.group_id(),
        canal.channel(),
        login.bind,
        login.contas
    );
}

/// Sondas `/health` e `/ready`; bloqueia até falha de bind, que é o único desfecho de erro.
fn servir_sondas(
    canal: &Canal,
    endereco: &str,
    controle: Arc<Controle>,
    prontidao: Arc<Prontidao>,
    metricas: Arc<ServiceMetrics>,
) -> Result<(), ExitCode> {
    servir_com_controle_estado(
        endereco,
        prontidao,
        vec![0; CANAIS_DA_INSTALACAO],
        controle,
        metricas,
    )
    .map_err(|erro| {
        eprintln!(
            "event=fatal motivo=bind group={} channel={} endereco={endereco} erro={erro}",
            canal.group_id(),
            canal.channel()
        );
        ExitCode::FAILURE
    })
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
