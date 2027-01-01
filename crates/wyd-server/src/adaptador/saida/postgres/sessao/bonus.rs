//! Caso de uso do `_MSG_ApplyBonus` ligado ao [super::postgres::SessaoPostgres].

use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::StoreError;

use super::SessaoPostgres;

pub(super) fn aplicar(
    banco: &SessaoPostgres,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    alteracao: AlteracaoDeBonus,
) -> Result<(), StoreError> {
    banco.em_contexto(|| {
        banco
            .core()
            .aplicar_bonus(sessao, conta, personagem, &alteracao)
    })
}
