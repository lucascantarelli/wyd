//! Handler de `_MSG_ReqTeleport` (`0x0290`) no CPSock.
//!
//! O ramo exige personagem em cena e sessão persistida, decodifica o `MSG_STANDARDPARM`
//! de 16 B, aplica a ponte dev-only de duas rotas quando habilitada e responde com
//! `_MSG_Action` de 52 B (`Effect=1`, `Speed=2`, `Route=0`, origem e destino).

use std::time::{SystemTime, UNIX_EPOCH};

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::{Action, ReqTeleport, WirePayload};

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::teleporte::Teleporte;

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

/// Monta e envia a `Action` de viagem (teleporte ou restart) com o `ClientTick` do servidor.
///
/// # Errors
///
/// Propaga erro de montagem ou escrita da resposta.
pub(super) fn responder_action_de_viagem(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    viagem: Teleporte,
    cena: Option<&CentralDeCena>,
) -> Result<Action, Erro> {
    let resposta = Action {
        pos_x: i16_coordenada(viagem.origem.x),
        pos_y: i16_coordenada(viagem.origem.y),
        effect: 1,
        speed: 2,
        route: [0u8; 24],
        target_x: i16_coordenada(viagem.destino.x),
        target_y: i16_coordenada(viagem.destino.y),
    };
    let id_mob = client_id(sessao);
    let tick = agora_ms();
    let responder =
        || resposta::responder_action_servidor(escritor, key_word, id_mob, tick, &resposta);
    if let Some(cena) = cena {
        cena.mover(sessao, &resposta, tick, responder)?;
    } else {
        responder()?;
    }
    Ok(resposta)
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
    let resposta = responder_action_de_viagem(
        escritor,
        pedido.key_word,
        aberta.session_id,
        teleporte,
        cena,
    )?;
    log(
        "info",
        "login",
        &format!(
            "result=teleporte sessao={} pos_x={} pos_y={} destino_x={} destino_y={}",
            aberta.session_id.get(),
            resposta.pos_x,
            resposta.pos_y,
            resposta.target_x,
            resposta.target_y
        ),
    );
    Ok(())
}
