//! Caso de uso dos comandos de GM ligado ao [super::SessaoPostgres].

use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::StoreError;

use super::SessaoPostgres;

pub(super) fn aplicar(
    banco: &SessaoPostgres,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    ajuste: GmAjuste,
) -> Result<(), StoreError> {
    banco.em_contexto(|| banco.core().aplicar_gm(sessao, conta, personagem, &ajuste))
}
