//! Handler CPSock de `_MSG_ApplyBonus` (`0x0277`): aloca pontos de score/especial
//! (tipos 0/1) e delega o tipo 2 (Skillmaster) a `bonus_skill.rs`.
//! Fonte: `_MSG_ApplyBonus.cpp`. Persiste em uma transação (`AlteracaoDeBonus`)
//! antes de atualizar a cena; tipos 0/1 sem pontos reenviam só score/etc; recusas
//! de regra não alteram estado e não têm texto legado (`H`: tabela ausente).

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{ApplyBonus, WirePayload};

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::apply_bonus::{self, DecisaoDeBonus, PlanoDeBonus};

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::resposta_comercio;
use super::super::resposta_score;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;
use super::client_id;

pub(super) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes), Some(cena)) = (aberta, sessoes, cena) else {
        log(
            "warn",
            "login",
            "result=applybonus_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    let sessao = aberta.session_id;
    if slot_em_cena.is_none() {
        log(
            "warn",
            "login",
            &format!(
                "result=applybonus_recusado sessao={} motivo=sem_personagem",
                sessao.get()
            ),
        );
        return Ok(());
    }
    let corpo = match ApplyBonus::decode_checked(&pedido.pacote) {
        Ok(corpo) => corpo,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=applybonus_recusado sessao={} motivo=corpo_invalido erro={erro}",
                    sessao.get()
                ),
            );
            return Ok(());
        }
    };
    let bonus_type = corpo.bonus_type;
    let detail = corpo.detail;
    let target_id = corpo.target_id;
    let Some(personagem) = cena.personagem_da_sessao(sessao) else {
        log(
            "warn",
            "login",
            &format!(
                "result=applybonus_recusado sessao={} motivo=sem_cena",
                sessao.get()
            ),
        );
        return Ok(());
    };
    if bonus_type == 2 {
        return super::bonus_skill::tratar(
            escritor,
            sessoes,
            aberta,
            cena,
            pedido.key_word,
            super::bonus_skill::PedidoDeSkill {
                detail,
                target_id,
                personagem: &personagem,
            },
        );
    }
    let decisao = apply_bonus::decidir(&personagem, bonus_type, detail);
    match decisao {
        DecisaoDeBonus::Aplicar(plano) => aplicar(
            escritor,
            sessoes,
            aberta,
            cena,
            pedido.key_word,
            bonus_type,
            &plano,
        ),
        DecisaoDeBonus::SomenteScore => {
            enviar_score(escritor, pedido.key_word, sessao, &personagem, cena)?;
            log(
                "info",
                "login",
                &format!(
                    "result=applybonus_sem_pontos sessao={} tipo={bonus_type}",
                    sessao.get()
                ),
            );
            Ok(())
        }
        DecisaoDeBonus::SomenteEtc => {
            resposta_comercio::responder_update_etc(
                escritor,
                pedido.key_word,
                client_id(sessao),
                &personagem,
            )?;
            log(
                "info",
                "login",
                &format!(
                    "result=applybonus_sem_pontos sessao={} tipo={bonus_type}",
                    sessao.get()
                ),
            );
            Ok(())
        }
        DecisaoDeBonus::Recusar(motivo) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=applybonus_recusado sessao={} tipo={bonus_type} detail={detail} target={target_id} motivo={motivo}",
                    sessao.get()
                ),
            );
            Ok(())
        }
        DecisaoDeBonus::Ignorar(motivo) => {
            log(
                "info",
                "login",
                &format!(
                    "result=applybonus_ignorado sessao={} tipo={bonus_type} detail={detail} target={target_id} motivo={motivo}",
                    sessao.get()
                ),
            );
            Ok(())
        }
    }
}

fn aplicar(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    cena: &CentralDeCena,
    key_word: u8,
    bonus_type: i16,
    plano: &PlanoDeBonus,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    if let Err(erro) = sessoes.aplicar_bonus(
        sessao,
        aberta.account_id,
        plano.depois.character_id,
        &plano.alteracao,
    ) {
        log(
            "warn",
            "login",
            &format!(
                "result=applybonus_persistencia_recusada sessao={} personagem={} tipo={bonus_type} erro={erro}",
                sessao.get(),
                plano.depois.character_id.get()
            ),
        );
        if matches!(
            erro,
            ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
        ) {
            return Err(Erro::Persistencia(format!("applybonus incerto: {erro}")));
        }
        return Ok(());
    }
    let Some(depois) = cena.aplicar_bonus_em_cena(sessao, &plano.depois) else {
        log(
            "warn",
            "login",
            &format!(
                "result=applybonus_cena_ausente sessao={} personagem={}",
                sessao.get(),
                plano.depois.character_id.get()
            ),
        );
        return Ok(());
    };
    if bonus_type == 0 {
        resposta_comercio::responder_update_etc(escritor, key_word, client_id(sessao), &depois)?;
        enviar_score(escritor, key_word, sessao, &depois, cena)?;
    } else {
        enviar_score(escritor, key_word, sessao, &depois, cena)?;
        resposta_comercio::responder_update_etc(escritor, key_word, client_id(sessao), &depois)?;
    }
    log(
        "info",
        "login",
        &format!(
            "result=applybonus sessao={} personagem={} tipo={bonus_type} score_bonus={} special_bonus={}",
            sessao.get(),
            depois.character_id.get(),
            depois.score_bonus,
            depois.special_bonus
            ),
    );
    Ok(())
}

fn enviar_score(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    resumo: &PersonagemResumo,
    cena: &CentralDeCena,
) -> Result<(), Erro> {
    resposta_score::responder_update_score(escritor, key_word, client_id(sessao), resumo)?;
    cena.anunciar_score_aos_observadores(sessao, resposta_score::update_score_de(resumo));
    Ok(())
}
