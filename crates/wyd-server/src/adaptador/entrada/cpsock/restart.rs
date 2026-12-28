//! Handler de `_MSG_Restart` (`0x0289`) no CPSock.
//!
//! O ramo exige personagem em cena e sessão persistida, decodifica o `MSG_STANDARD`
//! header-only de 12 B capturado no cliente 7662 (`ID=client_id`, `ClientTick` do cliente) e
//! responde com `_MSG_Action` de 52 B (`Effect=1`, `Speed=2`, `Route=0`, origem e spawn da
//! última cidade), reutilizando a visibilidade do teleporte. Personagem vivo mantém o
//! comportamento anterior (HP e score intocados). Personagem morto (HP zerado na cena e fora do
//! registro) renasce: HP restaurado para 2 (`H`, referência OpenWYD `_MSG_Restart`), persistido
//! por `SaveCharacterHp`, aplica a penalidade de EXP da referência (`G-03`, sem `PKDrop`),
//! reposicionado no spawn da última cidade, reinserido na cena e respondido com `UpdateScore`
//! (HP restaurado), `SetHpMp`, `PKInfo` próprio, `Action` e `UpdateEtc`; o layout/ordem e o valor
//! 2 seguem `H` até a captura 7662 (`tests/integracao/captura_restart.rs` valida a captura com
//! `WYD_CAPTURE_RESTART`).

use wyd_core::modelo::id::{AccountId, SessionId};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{Restart, SetHpMp, WirePayload};

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::progressao::curva_de_morte;
use crate::dominio::renascimento::{
    aplicar_item_de_morte, hp_de_renascimento, penalidade_de_morte, save_de_penalidade,
};
use crate::dominio::teleporte::Teleporte;

use super::conexao::Escritor;
use super::leitura::Pedido;
use super::resposta::responder_payload_com_tick;
use super::resposta_comercio::responder_update_etc;
use super::resposta_score::responder_update_score;
use super::selecao::{client_id, i16_coordenada};
use super::servidor::log;
use super::teleporte::responder_action_de_viagem;
use super::visibilidade::{CentralDeCena, Morto, RetiradaDoMorto};
use super::Erro;

struct DadosDeRenascimento {
    sessao: SessionId,
    conta: AccountId,
    key_word: u8,
    corpo: Morto,
    reinicio: Teleporte,
}

fn renascer(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
    dados: DadosDeRenascimento,
) -> Result<(), Erro> {
    let DadosDeRenascimento {
        sessao,
        conta,
        key_word,
        corpo,
        reinicio,
    } = dados;
    let id_cliente = client_id(sessao);
    let hp = hp_de_renascimento(corpo.personagem.hp_max);
    let curva = curva_de_morte();
    let mut personagem_penalidade = corpo.personagem.clone();
    personagem_penalidade.cp = corpo.cp_penalidade;
    let penalidade = penalidade_de_morte(&curva, &personagem_penalidade, corpo.tipo_morte);
    let save = save_de_penalidade(&corpo.personagem, &penalidade);
    if let Err(erro) = sessoes.persistir_hp(sessao, conta, corpo.personagem.character_id, hp) {
        log(
            "warn",
            "login",
            &format!(
                "result=restart_hp_recusado sessao={} personagem={} hp={hp} erro={erro}",
                sessao.get(),
                corpo.personagem.character_id.get()
            ),
        );
        if matches!(
            erro,
            ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
        ) {
            return Err(Erro::Persistencia(format!("restart incerto: {erro}")));
        }
        cena.devolver_morto(sessao, corpo);
        return Ok(());
    }
    if let Some(save) = save.as_ref() {
        if let Err(erro) =
            sessoes.persistir_recompensa(sessao, conta, corpo.personagem.character_id, save)
        {
            log(
                "warn",
                "login",
                &format!(
                    "result=restart_penalidade_recusada sessao={} personagem={} erro={erro}",
                    sessao.get(),
                    corpo.personagem.character_id.get()
                ),
            );
            if matches!(
                erro,
                ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
            ) {
                return Err(Erro::Persistencia(format!("restart incerto: {erro}")));
            }
            cena.devolver_morto(sessao, corpo);
            return Ok(());
        }
    }
    let Morto {
        personagem: mut revivido,
        tipo_morte,
        escritor,
        ..
    } = corpo;
    revivido.exp = penalidade.exp_depois;
    if let Some(mudanca) = save.as_ref().and_then(|save| save.equip.as_ref()) {
        aplicar_item_de_morte(&mut revivido.equip, mudanca);
    }
    revivido.hp = hp;
    revivido.current_score.hp = hp;
    revivido.pos_x = i16_coordenada(reinicio.destino.x);
    revivido.pos_y = i16_coordenada(reinicio.destino.y);
    revivido.last_city = None;
    responder_update_score(&escritor, key_word, id_cliente, &revivido)?;
    // `SetReqHp`/`SetReqMp` mantêm o alvo de pedido no piso do HP/MP atual; sem alvo de
    // poção modelado (`H`), o piso é o próprio valor restaurado/preservado.
    let hpmp = SetHpMp {
        hp,
        mp: revivido.mp,
        req_hp: hp,
        req_mp: revivido.mp,
    };
    responder_payload_com_tick(&escritor, key_word, id_cliente, 0, &hpmp)?;
    cena.registrar(sessao, escritor.clone(), revivido.clone());
    let resposta = responder_action_de_viagem(&escritor, key_word, sessao, reinicio, Some(cena))?;
    responder_update_etc(&escritor, key_word, id_cliente, &revivido)?;
    log(
        "info",
        "login",
        &format!(
            "result=restart sessao={} pos_x={} pos_y={} destino_x={} destino_y={} hp={hp} tipo={tipo_morte:?} exp={}->{}",
            sessao.get(),
            resposta.pos_x,
            resposta.pos_y,
            resposta.target_x,
            resposta.target_y,
            penalidade.exp_antes,
            penalidade.exp_depois
        ),
    );
    Ok(())
}

/// Renasce sozinho o morto cujo prazo de produto de 180 s venceu, reutilizando o fluxo do `Restart`.
pub(super) fn renascer_automatico(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
    sessao: SessionId,
    corpo: Morto,
) -> Result<(), Erro> {
    let reinicio = match sessoes.reiniciar_personagem(sessao) {
        Ok(reinicio) => reinicio,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=respawn_automatico_recusado sessao={} erro={erro}",
                    sessao.get()
                ),
            );
            cena.devolver_morto(sessao, corpo);
            return Ok(());
        }
    };
    let dados = DadosDeRenascimento {
        sessao,
        conta: corpo.personagem.account_id,
        key_word: corpo.escritor.key_word(),
        corpo,
        reinicio,
    };
    renascer(sessoes, cena, dados)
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
    let retirada = cena.map(|cena| cena.retirar_morto(aberta.session_id));
    match (cena, retirada) {
        (Some(cena), Some(RetiradaDoMorto::Retirado(corpo))) => {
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
                    cena.devolver_morto(aberta.session_id, *corpo);
                    return Ok(());
                }
            };
            let dados = DadosDeRenascimento {
                sessao: aberta.session_id,
                conta: aberta.account_id,
                key_word: pedido.key_word,
                corpo: *corpo,
                reinicio,
            };
            return renascer(sessoes, cena, dados);
        }
        (Some(_), Some(RetiradaDoMorto::Renascendo)) => {
            log(
                "info",
                "login",
                &format!(
                    "result=restart_ignorado sessao={} motivo=renascendo",
                    aberta.session_id.get()
                ),
            );
            return Ok(());
        }
        _ => {}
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
