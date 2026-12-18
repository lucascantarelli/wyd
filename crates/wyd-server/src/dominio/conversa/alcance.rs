//! Seleção de destinatários por canal, raio, vínculo, mute e papel de staff.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;

use super::{nome_igual, CanalDeChat, ParticipanteDeChat, RecusaDeChat, RAIO_GRITO, RAIO_LOCAL};

fn dentro(origem: Ponto, destino: Ponto, raio: i64) -> bool {
    let dx = i64::from(origem.x) - i64::from(destino.x);
    let dy = i64::from(origem.y) - i64::from(destino.y);
    dx * dx + dy * dy <= raio * raio
}

fn mudo(participante: &ParticipanteDeChat, autor: &[u8]) -> bool {
    participante
        .mudos
        .iter()
        .any(|nome| nome_igual(nome, autor))
}

/// Seleciona sessões que recebem a mensagem conforme canal, alcance, mute e staff.
///
/// # Errors
///
/// [`RecusaDeChat`] quando o canal exige vínculo/permissão ausente ou o par do
/// sussurro não está em cena.
pub fn selecionar_destinatarios(
    canal: CanalDeChat,
    remetente: &ParticipanteDeChat,
    alvo: Option<&[u8]>,
    participantes: &[ParticipanteDeChat],
) -> Result<Vec<SessionId>, RecusaDeChat> {
    let mut destinos = Vec::new();
    match canal {
        CanalDeChat::Local => {
            for p in participantes {
                if dentro(remetente.posicao, p.posicao, RAIO_LOCAL) && !mudo(p, &remetente.nome) {
                    destinos.push(p.sessao);
                }
            }
        }
        CanalDeChat::Grito => {
            for p in participantes {
                if dentro(remetente.posicao, p.posicao, RAIO_GRITO) {
                    destinos.push(p.sessao);
                }
            }
        }
        CanalDeChat::Global => {
            destinos.extend(participantes.iter().map(|p| p.sessao));
        }
        CanalDeChat::Party => {
            let grupo = remetente.party.ok_or(RecusaDeChat::SemParty)?;
            destinos.extend(
                participantes
                    .iter()
                    .filter(|p| p.party == Some(grupo))
                    .map(|p| p.sessao),
            );
        }
        CanalDeChat::Guilda => {
            let guilda = remetente.guilda.ok_or(RecusaDeChat::SemGuilda)?;
            destinos.extend(
                participantes
                    .iter()
                    .filter(|p| p.guilda == Some(guilda))
                    .map(|p| p.sessao),
            );
        }
        CanalDeChat::Sussurro => {
            let alvo = alvo.ok_or(RecusaDeChat::DestinoAusente)?;
            let destino = participantes
                .iter()
                .find(|p| nome_igual(&p.nome, alvo))
                .ok_or(RecusaDeChat::DestinoAusente)?;
            destinos.push(destino.sessao);
        }
        CanalDeChat::Gm => {
            if !remetente.staff {
                return Err(RecusaDeChat::SemPermissao);
            }
            destinos.extend(participantes.iter().filter(|p| p.staff).map(|p| p.sessao));
        }
    }
    Ok(destinos)
}
