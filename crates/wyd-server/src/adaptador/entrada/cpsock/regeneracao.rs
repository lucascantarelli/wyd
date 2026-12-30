//! Tick de regeneração natural (1 s) e persistência de HP/MP.

use std::sync::Arc;
#[cfg(not(test))]
use std::time::Duration;

use crate::aplicacao::sessao_persistida::SessoesDoCanal;

use super::servidor::log;
use super::visibilidade::CentralDeCena;

#[cfg(not(test))]
const INTERVALO_REGENERACAO: Duration = Duration::from_secs(1);

/// Aplica um tick de regeneração natural (1 s) e persiste HP/MP alterados.
pub(in crate::adaptador::entrada::cpsock) fn processar_regeneracao(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
) {
    for mudanca in cena.processar_tick_regen() {
        if let Some(Err(erro)) = cena.persistir_vida_da_sessao(
            sessoes,
            mudanca.sessao,
            mudanca.conta,
            mudanca.personagem,
        ) {
            log(
                "warn",
                "login",
                &format!(
                    "result=regen_persistencia_recusada sessao={} hp={} mp={} erro={erro}",
                    mudanca.sessao.get(),
                    mudanca.hp,
                    mudanca.mp
                ),
            );
        }
    }
}

/// Tick de regeneração a cada 1 s; em teste o loopback chama `processar_regeneracao`.
#[cfg(not(test))]
pub(super) fn iniciar_regeneracao(sessoes: Arc<SessoesDoCanal>, cena: Arc<CentralDeCena>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(INTERVALO_REGENERACAO);
        processar_regeneracao(&sessoes, &cena);
    });
}

#[cfg(test)]
pub(super) fn iniciar_regeneracao(_: Arc<SessoesDoCanal>, _: Arc<CentralDeCena>) {}
