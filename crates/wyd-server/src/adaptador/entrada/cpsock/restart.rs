//! Handler de `_MSG_Restart` (`0x0289`) no CPSock.
//!
//! O ramo exige personagem em cena e sessão persistida, decodifica o `MSG_STANDARD`
//! header-only de 12 B capturado no cliente 7662 (`ID=client_id`, `ClientTick` do cliente)
//! e responde com `_MSG_Action` de 52 B (`Effect=1`, `Speed=2`, `Route=0`, origem e spawn da
//! última cidade), reutilizando a visibilidade do teleporte. HP, score e inventário não são
//! tocados (D4=A).

use wyd_protocol::payload::{Restart, WirePayload};

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};

use super::conexao::Escritor;
use super::leitura::Pedido;
use super::servidor::log;
use super::teleporte::responder_action_de_viagem;
use super::visibilidade::CentralDeCena;
use super::Erro;

pub(super) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes)) = (aberta, sessoes) else {
        log(
            "warn",
            "login",
            "result=restart_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    if slot_em_cena.is_none() {
        log(
            "warn",
            "login",
            &format!(
                "result=restart_recusado sessao={} motivo=sem_personagem",
                aberta.session_id.get()
            ),
        );
        return Ok(());
    }
    if let Err(erro) = Restart::decode_checked(&pedido.pacote) {
        log(
            "warn",
            "login",
            &format!(
                "result=restart_recusado sessao={} motivo=corpo_invalido erro={erro}",
                aberta.session_id.get()
            ),
        );
        return Ok(());
    }
    let reinicio = match sessoes.reiniciar_personagem(aberta.session_id) {
        Ok(reinicio) => reinicio,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=restart_recusado sessao={} erro={erro}",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
    };
    let resposta =
        responder_action_de_viagem(escritor, pedido.key_word, aberta.session_id, reinicio, cena)?;
    log(
        "info",
        "login",
        &format!(
            "result=restart sessao={} pos_x={} pos_y={} destino_x={} destino_y={}",
            aberta.session_id.get(),
            resposta.pos_x,
            resposta.pos_y,
            resposta.target_x,
            resposta.target_y
        ),
    );
    Ok(())
}
