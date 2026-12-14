//! Escrita do lote dentro da transação: CAS da linha principal e as quatro linhas 1:1.
//!
//! A ordem é a da página dona: a principal primeiro (é ela que abre a versão nova), depois as
//! filhas. Qualquer falha aborta a transação inteira.

use sqlx::PgConnection;

use super::linhas;
use super::{invariant, unavailable};
use crate::adaptador::postgres::personagem;
use crate::aplicacao::salvar_personagem::{CharacterSave, SaveError};

/// Aplica o CAS e devolve a versão nova; sem linha, resolve entre conflito e ausência.
pub(super) async fn aplicar_principal(
    tx: &mut PgConnection,
    save: &CharacterSave,
) -> Result<i64, SaveError> {
    let versao = personagem::character_apply_save(tx, &linhas::principal(save))
        .await
        .map_err(|error| invariant(save.character_id, error))?;
    match versao {
        Some(versao) => Ok(versao),
        None => Err(conflito_ou_ausencia(tx, save).await),
    }
}

/// A versão lida não bateu: distingue conflito (linha existe) de personagem ausente.
async fn conflito_ou_ausencia(tx: &mut PgConnection, save: &CharacterSave) -> SaveError {
    match personagem::character_version(tx, save.character_id, save.account_id).await {
        Ok(Some(actual)) => SaveError::VersaoConflict {
            character_id: save.character_id,
            expected: save.expected_version,
            actual,
        },
        Ok(None) => SaveError::NotFound {
            character_id: save.character_id,
            account_id: save.account_id,
        },
        Err(error) => unavailable(error),
    }
}

/// Atualiza as quatro linhas 1:1; cada uma precisa existir, senão o lote reprova.
pub(super) async fn gravar_filhas(
    tx: &mut PgConnection,
    save: &CharacterSave,
) -> Result<(), SaveError> {
    let status = personagem::character_status_update(tx, save.character_id, &linhas::status(save))
        .await
        .map_err(|error| invariant(save.character_id, error))?;
    linhas::exigir_uma_linha(save.character_id, status, "game.character_status")?;

    let scores = personagem::character_scores_update(tx, save.character_id, &linhas::scores(save))
        .await
        .map_err(|error| invariant(save.character_id, error))?;
    linhas::exigir_uma_linha(save.character_id, scores, "game.character_scores")?;

    let especial =
        personagem::character_special_update(tx, save.character_id, &linhas::especial(save))
            .await
            .map_err(|error| invariant(save.character_id, error))?;
    linhas::exigir_uma_linha(save.character_id, especial, "game.character_special")?;

    let atalhos =
        personagem::character_short_skill_update(tx, save.character_id, &linhas::atalhos(save))
            .await
            .map_err(|error| invariant(save.character_id, error))?;
    linhas::exigir_uma_linha(save.character_id, atalhos, "game.character_short_skill")
}
