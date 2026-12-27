//! Caso de uso de comércio ligado ao [super::SessaoPostgres].

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::sessao::CharacterTradeSave;
use wyd_core::porta::core_repository::StoreError;

use super::SessaoPostgres;
use crate::porta::repositorio_sessao::TrocaDePersonagem;

pub(super) fn aplicar(
    banco: &SessaoPostgres,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    troca: TrocaDePersonagem,
) -> Result<(), StoreError> {
    let trade = CharacterTradeSave {
        coin_expected: troca.moeda_esperada,
        coin_after: troca.moeda_resultante,
        slot: troca.slot,
        expected_item: troca.item_esperado,
        after_item: troca.item_resultante,
    };
    banco.em_contexto(|| {
        let mut repositorio = banco.core();
        wyd_core::aplicacao::comercio::salvar_comercio_personagem(
            &mut repositorio,
            sessao,
            conta,
            personagem,
            trade,
        )
        .map(|_| ())
    })
}
