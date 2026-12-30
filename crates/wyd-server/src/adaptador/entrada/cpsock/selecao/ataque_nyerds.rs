//! Persistência e anúncio do Nyerds (769) que salvou a vítima da morte.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::renascimento::SLOT_ITEM_DE_MORTE;

use super::super::item_wire::item_bytes;
use super::super::servidor::log;
use super::super::visibilidade::{CentralDeCena, NyerdsSalvo};

pub(super) fn persistir(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
    sessao: SessionId,
    salvos: &[NyerdsSalvo],
) -> Option<ErroSessaoPersistida> {
    let mut incerto = None;
    for salvo in salvos {
        match sessoes.persistir_recompensa(salvo.sessao, salvo.conta, salvo.personagem, &salvo.save)
        {
            Ok(()) => {
                let item = salvo.item_depois.unwrap_or(ItemResumo::VAZIO);
                let bytes = item_bytes(item, SLOT_ITEM_DE_MORTE, 0);
                let slot = u16::try_from(SLOT_ITEM_DE_MORTE).unwrap_or(13);
                cena.enfileirar_send_item(salvo.sessao, 0, slot, bytes);
                cena.anunciar_vida(salvo.sessao);
                log(
                    "info",
                    "login",
                    &format!(
                        "result=nyerds_salvou sessao={} vitima={} personagem={} item_restante={} carga={}",
                        sessao.get(),
                        salvo.sessao.get(),
                        salvo.personagem.get(),
                        item.index,
                        item.refine
                    ),
                );
            }
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=nyerds_recompensa_recusada sessao={} vitima={} personagem={} erro={erro}",
                        sessao.get(),
                        salvo.sessao.get(),
                        salvo.personagem.get()
                    ),
                );
                if matches!(
                    erro,
                    ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
                ) && incerto.is_none()
                {
                    incerto = Some(erro);
                }
            }
        }
    }
    incerto
}
