//! Ordem de bootstrap do processo `wyd-server`.
//!
//! O processo é um composition root: identidade e endereço, saídas de linha de comando, serviços
//! opcionais por feature flag e, por último, as sondas que mantêm o processo vivo. Cada passo mora
//! no seu módulo — `sondas` lê o ambiente e responde `--health`/`--hash-senha`; `servicos` sobe as
//! threads de dreno, login, jogo e métricas. Este arquivo só encadeia a ordem.

mod servicos;
mod sondas;

use std::process::ExitCode;
use std::sync::Arc;

use wyd_server::channel::{Canal, CANAIS_DA_INSTALACAO};
use wyd_server::control::Controle;
use wyd_server::feature_flags::FeatureFlags;
use wyd_server::metrics::ServiceMetrics;

/// Executa o bootstrap inteiro; `Err` carrega o código de saída que o processo devolve.
pub(crate) fn executar() -> Result<(), ExitCode> {
    let canal = sondas::canal_do_ambiente()?;
    let endereco = sondas::endereco_de_saude(&canal);
    if sondas::sonda_pedida() {
        return sondas::sondar_saude(&endereco);
    }
    if let Some(senha) = sondas::argumento("--hash-senha") {
        return sondas::imprimir_hash(&senha);
    }
    let flags = FeatureFlags::from_env();
    servicos::subir_delivery(&flags);
    let login = sondas::login_do_ambiente();
    servicos::subir_login(&flags, &login);
    let metricas_bind = sondas::metricas_do_ambiente();
    let controle = Arc::new(Controle::do_ambiente());
    let game_bind = sondas::game_do_ambiente();
    servicos::subir_game(&flags, game_bind);
    let metricas = Arc::new(ServiceMetrics::new(CANAIS_DA_INSTALACAO));
    servicos::subir_metricas(&flags, &metricas_bind, metricas);
    anunciar_inicio(&canal, &endereco, &metricas_bind, &login);
    servir_sondas(&canal, &endereco, controle)
}

/// Linha única de início, com a identidade do canal e os binds efetivos.
fn anunciar_inicio(canal: &Canal, endereco: &str, metricas: &str, login: &sondas::Login) {
    println!(
        "event=start modo=eprod-passo0 group={} channel={} bind={endereco} metrics={metricas} login={} contas={}",
        canal.group_id(),
        canal.channel(),
        login.bind,
        login.contas
    );
}

/// Sondas `/health` e `/ready`; bloqueia até falha de bind, que é o único desfecho de erro.
fn servir_sondas(canal: &Canal, endereco: &str, controle: Arc<Controle>) -> Result<(), ExitCode> {
    wyd_server::health::servir_com_controle(endereco, true, vec![0; CANAIS_DA_INSTALACAO], controle)
        .map_err(|erro| {
            eprintln!(
                "event=fatal motivo=bind group={} channel={} endereco={endereco} erro={erro}",
                canal.group_id(),
                canal.channel()
            );
            ExitCode::FAILURE
        })
}
