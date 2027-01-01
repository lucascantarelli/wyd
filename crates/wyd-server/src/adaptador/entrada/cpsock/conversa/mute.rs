//! Estado global de mute e snoop do chat social.

use super::{CentralDeConversa, EstadoDaConversa};

fn existe_nome(estado: &EstadoDaConversa, chave: &[u8]) -> bool {
    estado.sessoes.values().any(|item| {
        item.presenca
            .as_ref()
            .is_some_and(|presenca| crate::dominio::conversa::nome_chave(&presenca.nome) == chave)
    })
}

pub(super) fn definir_mudo(conversa: &CentralDeConversa, nome: &[u8], ativo: bool) -> bool {
    let chave = crate::dominio::conversa::nome_chave(nome);
    let mut estado = conversa.trancar();
    if !existe_nome(&estado, &chave) {
        return false;
    }
    if ativo {
        if !estado.silenciados.contains(&chave) {
            estado.silenciados.push(chave);
        }
    } else {
        estado.silenciados.retain(|mudo| mudo != &chave);
    }
    true
}

pub(super) fn alternar_snoop(
    conversa: &CentralDeConversa,
    sessao: wyd_core::modelo::id::SessionId,
    nome: &[u8],
) -> Option<bool> {
    let chave = crate::dominio::conversa::nome_chave(nome);
    let mut estado = conversa.trancar();
    if !existe_nome(&estado, &chave) {
        return None;
    }
    let ativo = !estado
        .snoops
        .iter()
        .any(|(gm, alvo)| *gm == sessao && alvo == &chave);
    if ativo {
        estado.snoops.push((sessao, chave));
    } else {
        estado
            .snoops
            .retain(|(gm, alvo)| !(*gm == sessao && alvo == &chave));
    }
    Some(ativo)
}

pub(super) fn snoop_ids(
    estado: &EstadoDaConversa,
    sessao: wyd_core::modelo::id::SessionId,
    chave_remetente: &[u8],
) -> Vec<wyd_core::modelo::id::SessionId> {
    estado
        .snoops
        .iter()
        .filter(|(gm, alvo)| *gm != sessao && alvo == chave_remetente)
        .map(|(gm, _)| *gm)
        .collect()
}

pub(super) fn esta_silenciado(estado: &EstadoDaConversa, chave: &[u8]) -> bool {
    estado.silenciados.iter().any(|mudo| mudo == chave)
}

pub(super) fn anexar_snoop(
    ids: &mut Vec<wyd_core::modelo::id::SessionId>,
    snoops: &[wyd_core::modelo::id::SessionId],
    destinos: &std::collections::HashMap<
        wyd_core::modelo::id::SessionId,
        (std::sync::Arc<dyn super::DestinoDeChat>, bool),
    >,
) {
    for gm in snoops {
        if destinos.contains_key(gm) && !ids.contains(gm) {
            ids.push(*gm);
        }
    }
}

pub(super) fn silenciado() -> super::ResultadoDeChat {
    super::ResultadoDeChat::Recusado(crate::dominio::conversa::RecusaDeChat::Silenciado)
}
