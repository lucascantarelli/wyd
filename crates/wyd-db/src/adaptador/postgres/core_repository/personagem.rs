//! Criação e exclusão transacional de personagem no PostgreSQL.
//!
//! O servidor valida slot, classe e nome em domínio puro antes de chamar o
//! adaptador; aqui ficam a transação de criação/exclusão, o soft-delete com
//! liberação da sessão viva e a leitura da lista atualizada da conta. Nenhum
//! SQLSTATE ou linha sai daqui.

use sqlx::PgPool;
use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

use super::erros::{confirmar_commit, map_erro_sql};
use super::insercao::{inserir_personagem, inserir_satelites_e_itens};
use crate::adaptador::postgres::personagem;

/// Linha inicial de `game.character_item`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonagemItemNovo {
    /// Slot 0–79.
    pub slot: i16,
    /// `item_index`.
    pub item_index: i32,
    /// Quantidade (`qty`).
    pub qty: i32,
}

/// Dados já validados de um personagem novo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonagemNovo {
    /// Vaga 0–3 da conta.
    pub slot: i16,
    /// Nome em texto, já dentro da política de 1–15 bytes CP1252.
    pub nome: String,
    /// Código da classe do cliente (0–3).
    pub classe: i16,
    /// HP máximo inicial.
    pub hp_max: i32,
    /// MP máximo inicial.
    pub mp_max: i32,
    /// Força inicial.
    pub forca: i16,
    /// Inteligência inicial.
    pub inteligencia: i16,
    /// Destreza inicial.
    pub destreza: i16,
    /// Constituição inicial.
    pub constituicao: i16,
    /// Ouro inicial (`BaseMob.Coin`).
    pub coin: i64,
    /// Magia (`BaseMob.Magic`).
    pub magic: i32,
    /// Máscara de skills (`BaseMob.LearnedSkill`).
    pub learned_skill_mask: i64,
    /// Pontos de score livres.
    pub score_bonus: i32,
    /// Pontos de especial livres.
    pub special_bonus: i32,
    /// Pontos de skill livres.
    pub skill_bonus: i32,
    /// Crítico (`BaseMob.Critical`).
    pub critical: i16,
    /// Save mana (`BaseMob.SaveMana`).
    pub save_mana: i16,
    /// Ponto de retorno X (`BaseMob.SPX`).
    pub recall_x: i16,
    /// Ponto de retorno Y (`BaseMob.SPY`).
    pub recall_y: i16,
    /// Posição inicial X (`BaseMob.SPX`).
    pub pos_x: i16,
    /// Posição inicial Y (`BaseMob.SPY`).
    pub pos_y: i16,
    /// Regeneração de HP.
    pub regen_hp: i16,
    /// Regeneração de MP.
    pub regen_mp: i16,
    /// Resistências (fogo, gelo, trovão, magia).
    pub resist: [i16; 4],
    /// `Ac` base/current do template.
    pub ac: i32,
    /// `Damage` base/current do template.
    pub damage: i32,
    /// `AttackRun` base/current do template.
    pub attack_run: i16,
    /// `Direction` base/current do template.
    pub direction: i16,
    /// `ChaosRate` neutro de CP 0.
    pub chaos_rate: i16,
    /// `Special[4]` base/current.
    pub special: [i32; 4],
    /// `ShortSkill[4]`.
    pub short_skill: [i16; 4],
    /// Inventário inicial completo.
    pub itens: Vec<PersonagemItemNovo>,
}

fn conta_i64(conta: AccountId) -> Result<i64, StoreError> {
    i64::try_from(conta.get())
        .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))
}

/// Insere o personagem e todos os satélites na mesma transação e devolve a
/// lista viva atualizada da conta antes do `COMMIT`.
///
/// # Errors
///
/// Devolve [`StoreError`] quando a conta/slot/nome colide ou algum comando falha;
/// a falha na leitura da lista desfaz a transação inteira.
pub(super) async fn criar(
    pool: &PgPool,
    conta: AccountId,
    novo: &PersonagemNovo,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    let account_id = conta_i64(conta)?;
    let mut tx = pool.begin().await.map_err(|erro| map_erro_sql(&erro))?;
    let character_id = inserir_personagem(&mut tx, account_id, novo, None).await?;
    inserir_satelites_e_itens(&mut tx, character_id, novo).await?;

    let personagens = personagem::personagens_por_conta(&mut tx, account_id)
        .await
        .map_err(|erro| map_erro_sql(&erro))?;
    confirmar_commit(tx.commit().await)?;
    Ok(personagens)
}

/// Marca o personagem do slot/nome como excluído, libera a sessão viva e
/// devolve a lista viva atualizada da conta na mesma transação.
///
/// # Errors
///
/// Devolve [`StoreError::NotFound`] quando não existe personagem vivo com a
/// conta, vaga e nome, ou o erro da transação/`COMMIT`.
pub(super) async fn excluir(
    pool: &PgPool,
    conta: AccountId,
    slot: i16,
    nome: &str,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    let account_id = conta_i64(conta)?;
    let mut tx = pool.begin().await.map_err(|erro| map_erro_sql(&erro))?;
    let alvo: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM game.character \
          WHERE account_id = $1 AND slot = $2 \
            AND name_fold = lower(btrim($3)) AND deleted_at IS NULL \
          FOR UPDATE",
    )
    .bind(account_id)
    .bind(slot)
    .bind(nome)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|erro| map_erro_sql(&erro))?;
    let Some(character_id) = alvo else {
        return Err(StoreError::NotFound);
    };

    sqlx::query(
        "UPDATE game.session \
            SET released_at = now(), released_reason = 'character_deleted' \
          WHERE character_id = $1 AND released_at IS NULL",
    )
    .bind(character_id)
    .execute(&mut *tx)
    .await
    .map_err(|erro| map_erro_sql(&erro))?;

    sqlx::query("UPDATE game.character SET deleted_at = now() WHERE id = $1")
        .bind(character_id)
        .execute(&mut *tx)
        .await
        .map_err(|erro| map_erro_sql(&erro))?;

    let personagens = personagem::personagens_por_conta(&mut tx, account_id)
        .await
        .map_err(|erro| map_erro_sql(&erro))?;
    confirmar_commit(tx.commit().await)?;
    Ok(personagens)
}
