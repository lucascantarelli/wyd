//! Delta de NPCs na vista do jogador para seleção, passo e teleporte.
//!
//! Os NPCs ficam fixos em `CentralDeCena`; a seleção revela os que estão na janela de visão e o
//! passo/teleporte envia `RemoveMob` de quem saiu e `CreateMob` de quem entrou, na ordem em que
//! foram preparados.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::RemoveMob;

use super::entrega::{Aviso, FalhasDeCreateMob};
use super::fila::{FilaDeSaida, Quadro};
use super::mobs::MobsEmCena;
use crate::adaptador::entrada::cpsock::resposta_npc;
use crate::dominio::npc::NpcPronto;
use crate::dominio::visibilidade::na_vista;

/// NPCs que saíram e chegaram na vista entre a origem e o destino.
pub(super) struct DeltaNpcs<'a> {
    /// NPCs que saíram da vista, na ordem de `npcs`.
    pub(super) removidos: Vec<&'a NpcPronto>,
    /// NPCs que entraram na vista, na ordem de `npcs`.
    pub(super) criados: Vec<&'a NpcPronto>,
}

/// Calcula o delta de NPCs entre duas posições do jogador (Chebyshev).
pub(super) fn delta<'a>(
    npcs: &'a [NpcPronto],
    origem: Ponto,
    destino: Ponto,
    mobs: &MobsEmCena,
) -> DeltaNpcs<'a> {
    let mut delta = DeltaNpcs {
        removidos: Vec::new(),
        criados: Vec::new(),
    };
    for npc in npcs.iter().filter(|npc| mobs.visivel(npc.mob_id)) {
        let antes = na_vista(origem, npc.posicao);
        let depois = na_vista(destino, npc.posicao);
        if antes && !depois {
            delta.removidos.push(npc);
        } else if !antes && depois {
            delta.criados.push(npc);
        }
    }
    delta
}

fn enfileirar_criacoes(
    npcs: &[&NpcPronto],
    quadros: &mut Vec<Quadro>,
    falhas: &mut FalhasDeCreateMob,
) -> usize {
    let mut criacoes = 0usize;
    for npc in npcs {
        match resposta_npc::create_mob_npc(npc) {
            Ok(mob) => {
                quadros.push(Quadro::Criar(mob));
                criacoes += 1;
            }
            Err(erro) => falhas.registrar(&erro),
        }
    }
    criacoes
}

/// Enfileira o `CreateMob` dos NPCs na vista do jogador que entra em cena.
pub(super) fn revelar_na_entrada(
    sessao: SessionId,
    npcs: &[NpcPronto],
    posicao: Ponto,
    fila: &FilaDeSaida,
    mobs: &MobsEmCena,
) -> Vec<Aviso> {
    let na_janela: Vec<&NpcPronto> = npcs
        .iter()
        .filter(|npc| mobs.visivel(npc.mob_id) && na_vista(posicao, npc.posicao))
        .collect();
    let mut quadros = Vec::new();
    let mut falhas = FalhasDeCreateMob::novo();
    let criacoes = enfileirar_criacoes(&na_janela, &mut quadros, &mut falhas);
    fila.enviar(quadros);
    let mut avisos = Vec::new();
    falhas.drenar_avisos(&mut avisos);
    avisos.push(Aviso::info(format!(
        "result=visibilidade_npcs_entrada sessao={} criacoes={criacoes} falhas_construcao={}",
        sessao.get(),
        falhas.total()
    )));
    avisos
}

/// Enfileira `RemoveMob` dos NPCs que saíram e `CreateMob` dos que entraram na vista.
pub(super) fn despachar_no_mover(
    sessao: SessionId,
    fila: &FilaDeSaida,
    delta: &DeltaNpcs<'_>,
) -> Vec<Aviso> {
    let mut quadros = Vec::new();
    for npc in &delta.removidos {
        quadros.push(Quadro::Remover {
            id: npc.mob_id,
            tipo: RemoveMob::OUT_OF_VIEW,
        });
    }
    let mut falhas = FalhasDeCreateMob::novo();
    let criacoes = enfileirar_criacoes(&delta.criados, &mut quadros, &mut falhas);
    let remocoes = delta.removidos.len();
    fila.enviar(quadros);
    let mut avisos = Vec::new();
    if remocoes > 0 || criacoes > 0 || falhas.total() > 0 {
        falhas.drenar_avisos(&mut avisos);
        avisos.push(Aviso::info(format!(
            "result=visibilidade_npcs_mover sessao={} remocoes={remocoes} criacoes={criacoes} falhas_construcao={}",
            sessao.get(),
            falhas.total()
        )));
    }
    avisos
}
