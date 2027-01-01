//! Execução da `UnitOfWork` em uma única transação PostgreSQL.

mod arch;
mod bau;
mod bonus;
mod comercio;
mod gm;
mod operacoes;
mod posicao;
mod quest;
mod recompensa;
mod skill;
mod troca;
mod vida;

use super::erros::{confirmar_commit, map_erro_sql};
use super::mapeamento::sessao_para_snapshot;
use crate::adaptador::postgres::sessao;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::sessao::{CommitReceipt, SessionSnapshot, UnitOfWork};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

/// Aplica as operações na ordem, lê o estado final da última sessão afetada e
/// commita; qualquer falha antes do commit desfaz a unidade inteira.
pub(super) async fn executar(
    pool: &PgPool,
    unidade: UnitOfWork,
) -> Result<CommitReceipt, StoreError> {
    let mut tx = abrir(pool).await?;
    let resultado = aplicar_todas(&mut tx, &unidade).await;
    let sessao_final = match resultado {
        Ok(sessao_final) => sessao_final,
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(erro);
        }
    };
    let recibo = CommitReceipt::from(sessao_final);
    confirmar_commit(tx.commit().await)?;
    Ok(recibo)
}

pub(super) async fn aplicar_troca(
    pool: &PgPool,
    troca: wyd_core::modelo::troca::TrocaEntrePersonagens,
) -> Result<(), StoreError> {
    troca::aplicar(pool, troca).await
}

pub(super) async fn aplicar_gm(
    pool: &PgPool,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    ajuste: &GmAjuste,
) -> Result<(), StoreError> {
    gm::aplicar(pool, sessao, conta, personagem, ajuste).await
}

pub(super) async fn aplicar_bonus(
    pool: &PgPool,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    alteracao: &AlteracaoDeBonus,
) -> Result<(), StoreError> {
    bonus::aplicar(pool, sessao, conta, personagem, alteracao).await
}

pub(super) async fn aplicar_skill(
    pool: &PgPool,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    alteracao: &wyd_core::modelo::skill::AlteracaoDeSkill,
) -> Result<(), StoreError> {
    skill::aplicar(pool, sessao, conta, personagem, alteracao).await
}

pub(super) async fn estado_de_arch(
    pool: &PgPool,
    character_id: CharacterId,
) -> Result<Option<wyd_core::dominio::arch::EstadoDeArch>, StoreError> {
    arch::estado_de_arch(pool, character_id).await
}

pub(super) async fn concluir_quest_arch(
    pool: &PgPool,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    quest: wyd_core::dominio::arch::QuestArch,
) -> Result<Vec<wyd_core::dominio::arch::ConsumoDeArch>, StoreError> {
    arch::concluir_quest_arch(pool, sessao, conta, personagem, quest).await
}

pub(super) async fn criar_arch(
    pool: &PgPool,
    sessao: SessionId,
    conta: AccountId,
    mortal: CharacterId,
    novo: &super::PersonagemNovo,
) -> Result<wyd_core::dominio::arch::CriacaoDeArchGravada, StoreError> {
    arch::criar_arch(pool, sessao, conta, mortal, novo).await
}

pub(super) async fn abrir(pool: &PgPool) -> Result<Transaction<'_, Postgres>, StoreError> {
    let mut tx = pool.begin().await.map_err(|e| map_erro_sql(&e))?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *tx)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    sqlx::query("SET LOCAL lock_timeout = '1500ms'")
        .execute(&mut *tx)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    Ok(tx)
}

async fn aplicar_todas(
    tx: &mut Transaction<'_, Postgres>,
    unidade: &UnitOfWork,
) -> Result<SessionSnapshot, StoreError> {
    let mut alvo = None;
    for operacao in unidade.operacoes() {
        alvo = Some(operacoes::aplicar(&mut *tx, operacao).await?);
    }
    let session_id = alvo.ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
    sessao_final(&mut *tx, session_id).await
}

async fn sessao_final(
    conn: &mut PgConnection,
    session_id: i64,
) -> Result<SessionSnapshot, StoreError> {
    let row = sessao::session_load(conn, session_id)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    match row {
        Some(row) => sessao_para_snapshot(row),
        None => Err(StoreError::NotFound),
    }
}
