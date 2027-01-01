//! Auditoria dos comandos de GM no log do servidor (sem segredo nem texto livre).

use wyd_core::modelo::id::SessionId;

use crate::aplicacao::sessao_persistida::SessaoAberta;
use crate::dominio::gm::ComandoGm;

use super::super::servidor::log;

pub(super) fn auditar(
    aberta: &SessaoAberta,
    sessao: SessionId,
    comando: &str,
    resultado: &str,
    coords: Option<(i32, i32)>,
) {
    let destino = coords.map_or_else(String::new, |(x, y)| format!(" x={x} y={y}"));
    log(
        "info",
        "login",
        &format!(
            "result=gm_comando sessao={} conta={} comando={comando} resultado={resultado}{destino}",
            sessao.get(),
            aberta.account_id.get()
        ),
    );
}

pub(super) fn nome_do_comando(comando: &ComandoGm) -> &'static str {
    match comando {
        ComandoGm::Teleport { .. } => "move",
        ComandoGm::Goto { .. } => "goto",
        ComandoGm::Set { .. } => "set",
        ComandoGm::Item { .. } => "item",
        ComandoGm::Heal => "heal",
        ComandoGm::Notice { .. } => "notice",
        ComandoGm::Save => "save",
        ComandoGm::Kick { .. } => "kick",
        ComandoGm::Mute { .. } => "mute",
        ComandoGm::Snoop { .. } => "snoop",
        ComandoGm::AllSummon => "allsummon",
        ComandoGm::Create { .. } => "create",
    }
}
