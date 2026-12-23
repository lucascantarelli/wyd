//! Reconciliação `GridMulticast`/`moveMulticast` para passo e teleporte.
//!
//! Compara a janela de visão antiga com a nova de cada sessão em cena, classifica o delta e
//! reconcilia posição e `visiveis` sob o lock global, enfileira `CreateMob`/`PKInfo`/`Action`/
//! `RemoveMob` nas filas ordenadas por sessão, escreve a resposta ao movente fora do lock e espera
//! a confirmação dos quadros próprios.

use std::collections::HashSet;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::Action;

use super::super::selecao::client_id;
use super::super::servidor::log;
use super::entrega;
use super::fila;
use super::{mob_normal, CentralDeCena};
use crate::dominio::visibilidade::{delta_de_visibilidade, na_vista, DeltaDeVisibilidade};

pub(super) fn mover<F>(
    central: &CentralDeCena,
    sessao: SessionId,
    action: &Action,
    tick: u32,
    escrever_resposta: F,
) -> Result<(), super::super::Erro>
where
    F: FnOnce() -> Result<(), super::super::Erro>,
{
    let destino = Ponto::novo(i32::from(action.target_x), i32::from(action.target_y));
    let mut mapa = central.trancar();
    let Some(mover) = mapa.get(&sessao) else {
        drop(mapa);
        return escrever_resposta();
    };
    let mut afetados = Vec::new();
    let mut remover_mover = Vec::new();
    let mut remover_ids = Vec::new();
    let mut criar_mover = Vec::new();
    let mut criar_mover_ok = HashSet::new();
    for (id, item) in mapa.iter().filter(|(id, _)| **id != sessao) {
        let agora = na_vista(destino, item.posicao);
        let delta_observador = delta_de_visibilidade(item.visiveis.contains(&sessao), agora);
        if delta_observador != DeltaDeVisibilidade::Nenhum {
            afetados.push((*id, delta_observador));
        }
        let delta_mover = delta_de_visibilidade(mover.visiveis.contains(id), agora);
        match delta_mover {
            DeltaDeVisibilidade::AcaoERemover => {
                remover_mover.push(client_id(*id));
                remover_ids.push(*id);
            }
            DeltaDeVisibilidade::CriarEAcao => {
                let resultado = mob_normal(&item.personagem, *id, item.posicao);
                if resultado.is_ok() {
                    criar_mover_ok.insert(*id);
                }
                criar_mover.push(resultado);
            }
            DeltaDeVisibilidade::Nenhum | DeltaDeVisibilidade::Acao => {}
        }
    }
    let criar_mob = afetados
        .iter()
        .any(|(_, delta)| *delta == DeltaDeVisibilidade::CriarEAcao)
        .then(|| mob_normal(&mover.personagem, sessao, destino));
    let tem_mover = !remover_mover.is_empty() || !criar_mover.is_empty();
    if let Some(mover) = mapa.get_mut(&sessao) {
        mover.posicao = destino;
    }
    if afetados.is_empty() && !tem_mover {
        drop(mapa);
        return escrever_resposta();
    }
    let id_mob = client_id(sessao);
    let mut falhas_de_create = entrega::FalhasDeCreateMob::novo();
    let mut acoes = 0usize;
    let mut remocoes = 0usize;
    let mut criacoes = 0usize;
    for &(id, delta) in &afetados {
        let Some(item) = mapa.get_mut(&id) else {
            continue;
        };
        let contagem = entrega::despachar_movimento(
            &item.fila,
            delta,
            criar_mob.as_ref(),
            id_mob,
            tick,
            action,
            &mut falhas_de_create,
        );
        acoes += contagem.acoes;
        remocoes += contagem.remocoes;
        criacoes += contagem.criacoes;
        match delta {
            DeltaDeVisibilidade::AcaoERemover => {
                item.visiveis.remove(&sessao);
            }
            DeltaDeVisibilidade::CriarEAcao if contagem.criacoes == 1 => {
                item.visiveis.insert(sessao);
            }
            _ => {}
        }
    }
    let mut avisos = Vec::new();
    falhas_de_create.drenar_avisos(&mut avisos);
    let falhas_construcao = falhas_de_create.total();
    let fila_mover = mapa.get(&sessao).map(|item| item.fila.clone());
    let portao = if tem_mover && fila_mover.is_some() {
        Some(fila::Portao::novo())
    } else {
        None
    };
    if let (Some(fila_mover), Some(portao)) = (&fila_mover, &portao) {
        fila_mover.portao(std::sync::Arc::clone(portao));
    }
    let abertura = portao.map(fila::Abertura);
    let confirmacao = match (&fila_mover, tem_mover) {
        (Some(fila_mover), true) => {
            avisos.extend(entrega::atualizar_vista_do_mover(
                sessao,
                fila_mover,
                remover_mover,
                criar_mover,
            ));
            Some(fila_mover.confirmar())
        }
        _ => None,
    };
    if tem_mover {
        if let Some(mover) = mapa.get_mut(&sessao) {
            for id in &remover_ids {
                mover.visiveis.remove(id);
            }
            for id in &criar_mover_ok {
                mover.visiveis.insert(*id);
            }
        }
    }
    drop(mapa);
    entrega::emitir(avisos);
    let resposta = escrever_resposta();
    drop(abertura);
    if let Some(confirmacao) = confirmacao {
        let _ = confirmacao.recv();
    }
    log(
        "info",
        "login",
        &format!(
            "result=visibilidade sessao={} acoes={acoes} remocoes={remocoes} criacoes={criacoes} falhas_construcao={falhas_construcao}",
            sessao.get()
        ),
    );
    resposta
}
