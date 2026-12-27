//! Casos de uso da quest ligados ao [super::SessaoPostgres].

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::quest::{CharacterQuestSave, ItemQuestSave, QUEST_CAMPO_DE_TREINAMENTO};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

use super::SessaoPostgres;
use crate::dominio::quest::{EstadoDaQuest, Progresso};
use crate::porta::quest::AlteracaoDeQuest;

/// Lê o estado e exige a forma gravada pelo servidor: linha presente com
/// `step` 1..=4, `progress = 1` e `completed_at` só no passo 4; ausente vira 0.
pub(super) fn estado(
    banco: &SessaoPostgres,
    personagem: CharacterId,
) -> Result<EstadoDaQuest, StoreError> {
    let lido = banco
        .em_contexto(|| banco.core().estado_da_quest(personagem))?
        .ok_or(StoreError::NotFound)?;
    let etapas = u8::try_from(lido.etapas)
        .ok()
        .and_then(Progresso::de_etapas)
        .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
    let progresso_esperado = if etapas.etapas() == 0 { 0 } else { 1 };
    if lido.progresso != progresso_esperado || lido.concluida != (etapas.etapas() == 4) {
        return Err(StoreError::InvariantViolation(InvariantViolation::Other));
    }
    Ok(EstadoDaQuest {
        progresso: etapas,
        mortal: lido.tier.eq_ignore_ascii_case("mortal"),
    })
}

pub(super) fn aplicar(
    banco: &SessaoPostgres,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    alteracao: AlteracaoDeQuest,
) -> Result<(), StoreError> {
    let save = CharacterQuestSave {
        quest_code: QUEST_CAMPO_DE_TREINAMENTO.to_owned(),
        etapa_esperada: alteracao.etapa_esperada,
        etapa_resultante: alteracao.etapa_resultante,
        itens: alteracao
            .itens
            .into_iter()
            .map(|item| ItemQuestSave {
                slot: item.slot,
                esperado: item.item_esperado,
                resultado: item.item_resultante,
            })
            .collect(),
    };
    banco.em_contexto(|| {
        let mut repositorio = banco.core();
        wyd_core::aplicacao::quest::salvar_quest_personagem(
            &mut repositorio,
            sessao,
            conta,
            personagem,
            save,
        )
        .map(|_| ())
    })
}
