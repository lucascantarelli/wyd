//! Caso de uso do avanço da quest do Campo de Treinamento (`G-08`).

use super::comercio::item_valido;
use super::sessao::{executar, Releitura};
use crate::modelo::id::{AccountId, CharacterId, SessionId};
use crate::modelo::quest::{CharacterQuestSave, MAX_SLOT_QUEST};
use crate::modelo::sessao::{CommitReceipt, Operacao, UnitOfWork};
use crate::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};

const MAX_ITENS_QUEST: usize = 16;

/// Grava o avanço de etapa da quest e as mudanças de item na sessão viva.
///
/// Valida a forma do avanço (código não vazio, etapas consecutivas em `1..=4`,
/// slots únicos em `0..=79` e presença/valor de item alterados) e a sessão com o
/// personagem selecionado; o adaptador reforça tudo com CAS na transação.
///
/// # Errors
///
/// `NotFound` para sessão ausente; `VersionConflict` para sessão liberada ou que
/// selecionou outro personagem; `InvariantViolation::Other` para avanço
/// malformado; e os erros de leitura/commit do adaptador.
pub fn salvar_quest_personagem<R: CoreRepository + ?Sized>(
    repositorio: &mut R,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    save: CharacterQuestSave,
) -> Result<CommitReceipt, StoreError> {
    if !quest_valida(&save) {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    let sessao = repositorio
        .load_session(session_id)?
        .ok_or(StoreError::NotFound)?;
    if sessao.account_id != account_id {
        return Err(StoreError::InvariantViolation(
            InvariantViolation::SessionAccountMismatch,
        ));
    }
    if !sessao.esta_viva() || sessao.character_id != Some(character_id) {
        return Err(StoreError::VersionConflict);
    }
    let unidade = UnitOfWork::nova(Operacao::SaveCharacterQuest {
        session_id,
        account_id,
        character_id,
        save,
    });
    executar(
        repositorio,
        unidade,
        Releitura::SessaoEPersonagem {
            session_id,
            character_id,
            account_id,
        },
    )
}

fn quest_valida(save: &CharacterQuestSave) -> bool {
    if save.quest_code.trim().is_empty()
        || save.etapa_esperada.checked_add(1) != Some(save.etapa_resultante)
        || !(1..=4).contains(&save.etapa_resultante)
        || save.itens.len() > MAX_ITENS_QUEST
    {
        return false;
    }
    save.itens.iter().enumerate().all(|(indice, item)| {
        item.slot <= MAX_SLOT_QUEST
            && save.itens[..indice]
                .iter()
                .all(|antes| antes.slot != item.slot)
            && mudanca_valida(item)
    })
}

fn mudanca_valida(item: &crate::modelo::quest::ItemQuestSave) -> bool {
    if item
        .esperado
        .as_ref()
        .is_some_and(|valor| !item_valido(valor))
        || item
            .resultado
            .as_ref()
            .is_some_and(|valor| !item_valido(valor))
    {
        return false;
    }
    match (&item.esperado, &item.resultado) {
        (None, None) => false,
        (Some(antes), Some(depois)) => antes != depois,
        _ => true,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::personagem::ItemResumo;
    use crate::modelo::quest::ItemQuestSave;

    fn item(index: i16) -> ItemResumo {
        ItemResumo {
            index,
            qty: 1,
            ..ItemResumo::VAZIO
        }
    }

    fn save(esperada: u8, resultante: u8, itens: Vec<ItemQuestSave>) -> CharacterQuestSave {
        CharacterQuestSave {
            quest_code: "campo_de_treinamento".to_owned(),
            etapa_esperada: esperada,
            etapa_resultante: resultante,
            itens,
        }
    }

    fn mudanca(
        slot: u8,
        esperado: Option<ItemResumo>,
        resultado: Option<ItemResumo>,
    ) -> ItemQuestSave {
        ItemQuestSave {
            slot,
            esperado,
            resultado,
        }
    }

    #[test]
    fn validacao_de_character_quest_save_cobre_etapas_itens_e_slots() {
        assert!(quest_valida(&save(0, 1, Vec::new())));
        assert!(quest_valida(&save(
            3,
            4,
            vec![mudanca(16, None, Some(item(481)))]
        )));
        assert!(quest_valida(&save(
            1,
            2,
            vec![mudanca(79, Some(item(451)), None)]
        )));
        for (esperada, resultante) in [(0, 0), (0, 2), (4, 5), (255, 0), (255, 255)] {
            assert!(
                !quest_valida(&save(esperada, resultante, Vec::new())),
                "{esperada}->{resultante}"
            );
        }
        let mut sem_codigo = save(0, 1, Vec::new());
        sem_codigo.quest_code = "  ".to_owned();
        assert!(!quest_valida(&sem_codigo));
        assert!(!quest_valida(&save(
            0,
            1,
            vec![mudanca(80, None, Some(item(682)))]
        )));
        assert!(!quest_valida(&save(
            0,
            1,
            vec![
                mudanca(16, None, Some(item(682))),
                mudanca(16, Some(item(682)), None),
            ]
        )));
        assert!(!quest_valida(&save(0, 1, vec![mudanca(16, None, None)])));
        assert!(!quest_valida(&save(
            0,
            1,
            vec![mudanca(16, Some(item(682)), Some(item(682)))]
        )));
        assert!(!quest_valida(&save(
            0,
            1,
            vec![mudanca(
                16,
                None,
                Some(ItemResumo {
                    qty: 0,
                    ..item(682)
                }),
            )]
        )));
        let muitos = (0..=16)
            .map(|slot| mudanca(slot, None, Some(item(682))))
            .collect();
        assert!(!quest_valida(&save(0, 1, muitos)));
    }
}
