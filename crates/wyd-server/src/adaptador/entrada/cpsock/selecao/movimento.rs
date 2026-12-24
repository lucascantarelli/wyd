//! Tratamento do passo autoritativo (`Action`) na seleção de personagem.

use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{Action, WirePayload};

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::velocidade;

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::resposta;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;
use super::i16_coordenada;

pub(crate) fn tratar_action(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes)) = (aberta, sessoes) else {
        let motivo = "result=movimento_recusado motivo=sessao_ausente";
        log("warn", "login", motivo);
        return Ok(());
    };
    let sessao = aberta.session_id;
    let action = match Action::decode_checked(&pedido.pacote) {
        Ok(action) => action,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!("result=movimento_recusado motivo=corpo_invalido erro={erro}"),
            );
            return Ok(());
        }
    };
    let destino = Ponto::novo(i32::from(action.target_x), i32::from(action.target_y));
    let attack_run = sessoes.attack_run_da_sessao(sessao);
    let (velocidade, divergente) = velocidade::velocidade_efetiva(action.speed, attack_run);
    if divergente {
        log(
            "warn",
            "login",
            &format!(
                "result=movimento_speed_ajustado sessao={} recebido={} efetivo={velocidade} attack_run={attack_run}",
                sessao.get(),
                action.speed
            ),
        );
    }
    let resultado =
        match sessoes.mover_personagem_com_velocidade(aberta.session_id, destino, velocidade) {
            Ok(posicao) => posicao,
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=movimento_recusado sessao={} erro={erro}",
                        aberta.session_id.get()
                    ),
                );
                return Ok(());
            }
        };
    let (x, y) = (i16_coordenada(resultado.x), i16_coordenada(resultado.y));
    let resposta_passo = Action {
        pos_x: x,
        pos_y: y,
        target_x: x,
        target_y: y,
        speed: i32::try_from(velocidade).unwrap_or(i32::from(velocidade::VELOCIDADE_MAXIMA as u8)),
        ..action
    };
    let responder = || {
        resposta::responder_action(
            escritor,
            pedido.key_word,
            pedido.client_tick,
            &resposta_passo,
        )
    };
    if let Some(cena) = cena {
        let tick = super::super::teleporte::agora_ms();
        cena.mover(sessao, &resposta_passo, tick, responder)?;
    } else {
        responder()?;
    }
    log(
        "info",
        "login",
        &format!(
            "result=passo sessao={} pos_x={x} pos_y={y} client_tick={}",
            aberta.session_id.get(),
            pedido.client_tick
        ),
    );
    Ok(())
}
