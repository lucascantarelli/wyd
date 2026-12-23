//! Handler de `_MSG_ReqTeleport` (`0x0290`) no CPSock.
//!
//! O ramo exige personagem em cena e sessão persistida, decodifica o `MSG_STANDARDPARM`
//! de 16 B, aplica a ponte dev-only de duas rotas quando habilitada e responde com
//! `_MSG_Action` de 52 B (`Effect=1`, `Speed=2`, `Route=0`, origem e destino).

use std::time::{SystemTime, UNIX_EPOCH};

use wyd_protocol::payload::{Action, ReqTeleport, WirePayload};

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};

use super::conexao::Escritor;
use super::leitura::Pedido;
use super::resposta;
use super::selecao::{client_id, i16_coordenada};
use super::servidor::log;
use super::visibilidade::CentralDeCena;
use super::Erro;

/// Relógio do servidor em milissegundos, truncado em `u32` como `timeGetTime`.
pub(super) fn agora_ms() -> u32 {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracao| duracao.as_millis() & u128::from(u32::MAX))
        .unwrap_or(0);
    u32::try_from(ms).unwrap_or(0)
}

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
            "result=teleporte_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    if slot_em_cena.is_none() {
        log(
            "warn",
            "login",
            &format!(
                "result=teleporte_recusado sessao={} motivo=sem_personagem",
                aberta.session_id.get()
            ),
        );
        return Ok(());
    }
    if let Err(erro) = ReqTeleport::decode_checked(&pedido.pacote) {
        log(
            "warn",
            "login",
            &format!(
                "result=teleporte_recusado sessao={} motivo=corpo_invalido erro={erro}",
                aberta.session_id.get()
            ),
        );
        return Ok(());
    }
    let teleporte = match sessoes.teleportar_personagem_dev(aberta.session_id) {
        Ok(Some(teleporte)) => teleporte,
        Ok(None) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=teleporte_recusado sessao={} motivo=rota_ausente",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=teleporte_recusado sessao={} erro={erro}",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
    };
    let origem_x = i16_coordenada(teleporte.origem.x);
    let origem_y = i16_coordenada(teleporte.origem.y);
    let destino_x = i16_coordenada(teleporte.destino.x);
    let destino_y = i16_coordenada(teleporte.destino.y);
    let resposta_teleporte = Action {
        pos_x: origem_x,
        pos_y: origem_y,
        effect: 1,
        speed: 2,
        route: [0u8; 24],
        target_x: destino_x,
        target_y: destino_y,
    };
    let id_mob = client_id(aberta.session_id);
    let tick = agora_ms();
    let responder = || {
        resposta::responder_action_servidor(
            escritor,
            pedido.key_word,
            id_mob,
            tick,
            &resposta_teleporte,
        )
    };
    if let Some(cena) = cena {
        cena.mover(aberta.session_id, &resposta_teleporte, tick, responder)?;
    } else {
        responder()?;
    }
    log(
        "info",
        "login",
        &format!(
            "result=teleporte sessao={} pos_x={origem_x} pos_y={origem_y} destino_x={destino_x} destino_y={destino_y}",
            aberta.session_id.get()
        ),
    );
    Ok(())
}
