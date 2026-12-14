//! Save em lote do personagem e flush de shutdown.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/transfer/save.md`. Uma transação por lote, CAS na
//! coluna `version` e erro que nomeia o personagem pelo identificador. O lote não inclui campo sem
//! decisão de modelo: `content_version`, `updated_at`, `deleted_at` e inventário ficam de fora.
//!
//! A transação e o SQL do lote ficam no adaptador. Esta camada guarda os tipos, a fila e o flush;
//! `save_batch` só delega à porta do personagem.

mod fila;
mod tipos;

pub use fila::{shutdown, EnqueueError, SaveQueue, ShutdownRelatorio};
pub use tipos::{
    CharacterFields, CharacterSave, SaveError, SaveReceipt, ScoresFields, ShortSkillFields,
    SpecialFields, StatusFields,
};

/// Grava o lote inteiro ou nada, com CAS na versão esperada.
///
/// # Errors
///
/// [`SaveError::NotFound`], [`SaveError::VersaoConflict`], [`SaveError::Invariant`] e
/// [`SaveError::Unavailable`]; nenhuma variante carrega nome, login ou outro dado pessoal.
pub async fn save_batch(
    pool: &crate::pool::Pool,
    save: &CharacterSave,
) -> Result<SaveReceipt, SaveError> {
    crate::porta::personagem::save_batch(pool.inner(), save).await
}
