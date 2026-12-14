//! Persistência do lote de save do personagem.
//!
//! A transação, o CAS e as quatro linhas 1:1 vivem aqui. A camada
//! `aplicacao::salvar_personagem` só encadeia a fila e chama esta porta.

mod escrita;
mod linhas;

use crate::aplicacao::salvar_personagem::{CharacterSave, SaveError, SaveReceipt};
use sqlx::postgres::PgDatabaseError;
use sqlx::PgPool;

/// Grava o lote inteiro ou nada, com CAS na versão esperada.
///
/// # Errors
///
/// [`SaveError::NotFound`], [`SaveError::VersaoConflict`], [`SaveError::Invariant`] e
/// [`SaveError::Unavailable`]; nenhuma variante carrega nome, login ou outro dado pessoal.
pub async fn save_batch(pool: &PgPool, save: &CharacterSave) -> Result<SaveReceipt, SaveError> {
    let mut tx = pool.begin().await.map_err(unavailable)?;
    let version = escrita::aplicar_principal(&mut tx, save).await?;
    escrita::gravar_filhas(&mut tx, save).await?;
    tx.commit().await.map_err(unavailable)?;
    Ok(SaveReceipt {
        character_id: save.character_id,
        version,
    })
}

fn unavailable(error: sqlx::Error) -> SaveError {
    SaveError::Unavailable {
        detail: crate::migracao::erro::redigir_dsn(&error.to_string()),
    }
}

fn invariant(character_id: i64, error: sqlx::Error) -> SaveError {
    if let Some(db) = error.as_database_error() {
        let code = db.code();
        if matches!(
            code.as_deref(),
            Some("23514" | "23503" | "23505" | "23502" | "22003")
        ) {
            let nome = db
                .try_downcast_ref::<PgDatabaseError>()
                .and_then(PgDatabaseError::constraint)
                .map_or_else(|| "constraint sem nome".to_owned(), str::to_owned);
            return SaveError::Invariant {
                character_id,
                detail: format!("constraint {nome}"),
            };
        }
    }
    unavailable(error)
}

fn missing_child(character_id: i64, tabela: &str) -> SaveError {
    SaveError::Invariant {
        character_id,
        detail: format!("linha 1:1 ausente em {tabela}"),
    }
}
