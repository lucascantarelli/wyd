//! Save em lote do personagem e flush de shutdown.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/transfer/save.md`. Uma transação por lote, CAS na
//! coluna `version` e erro que nomeia o personagem pelo identificador. O lote não inclui campo sem
//! decisão de modelo: `content_version`, `updated_at`, `deleted_at` e inventário ficam de fora.
//!
//! `save_batch` só encadeia as fases: `linhas` traduz o lote para as linhas do repo e `escrita`
//! executa o CAS e as quatro atualizações 1:1 dentro da mesma transação. Os tipos de valor e erro
//! ficam em `tipos`; a fila e o flush de shutdown, em `fila`.

mod escrita;
mod fila;
mod linhas;
mod tipos;

pub use fila::{shutdown, EnqueueError, SaveQueue, ShutdownRelatorio};
pub use tipos::{
    CharacterFields, CharacterSave, SaveError, SaveReceipt, ScoresFields, ShortSkillFields,
    SpecialFields, StatusFields,
};

use sqlx::PgPool;
use tipos::unavailable;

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
