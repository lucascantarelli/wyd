//! Quests oficiais e criação do Arch na mesma transação dos itens consumidos.
//!
//! O servidor valida a regra pura antes de chamar; aqui o estado é relido sob
//! trava de sessão/conta/personagem e a mesma regra decide de novo. Divergência
//! entre a leitura do caso de uso e o estado travado vira `VersionConflict`.

use super::super::erros::{confirmar_commit, map_erro_sql};
use super::super::insercao::{inserir_personagem, inserir_satelites_e_itens};
use super::super::mapeamento::i64_de_u64;
use super::super::PersonagemNovo;
use super::abrir;
use super::bau::travar_sessao_e_personagem;
use super::comercio::map_item_error;
use crate::adaptador::postgres::personagem;
use sqlx::{PgConnection, PgPool};
use wyd_core::dominio::arch::{
    planejar_conclusao_quest_arch, validar_criacao_arch, ConsumoDeArch, CriacaoDeArchGravada,
    EstadoDeArch, LugarDoItemArch, QuestArch, VAGA_ARCH,
};
use wyd_core::dominio::personagem::Classe;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

fn cid_i64(character_id: CharacterId) -> Result<i64, StoreError> {
    i64_de_u64(character_id.get()).ok_or(StoreError::VersionConflict)
}

fn erro_interno() -> StoreError {
    StoreError::InvariantViolation(InvariantViolation::Other)
}

async fn estado_travado(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<EstadoDeArch, StoreError> {
    personagem::estado_arch(conn, character_id)
        .await
        .map_err(|e| map_erro_sql(&e))?
        .ok_or(StoreError::InvariantViolation(
            InvariantViolation::CharacterNotAvailable,
        ))
}

pub(super) async fn estado_de_arch(
    pool: &PgPool,
    character_id: CharacterId,
) -> Result<Option<EstadoDeArch>, StoreError> {
    let cid = cid_i64(character_id)?;
    let mut conn = pool.acquire().await.map_err(|e| map_erro_sql(&e))?;
    personagem::estado_arch(&mut conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))
}

pub(super) async fn concluir_quest_arch(
    pool: &PgPool,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    quest: QuestArch,
) -> Result<Vec<ConsumoDeArch>, StoreError> {
    let mut tx = abrir(pool).await?;
    let resultado = concluir_em(&mut tx, session_id, account_id, character_id, quest).await;
    let consumo = match resultado {
        Ok(consumo) => consumo,
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(erro);
        }
    };
    confirmar_commit(tx.commit().await)?;
    Ok(consumo)
}

async fn concluir_em(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    character_id: CharacterId,
    quest: QuestArch,
) -> Result<Vec<ConsumoDeArch>, StoreError> {
    travar_sessao_e_personagem(conn, session_id, account_id, character_id).await?;
    let cid = cid_i64(character_id)?;
    let estado = estado_travado(conn, cid).await?;
    let plano =
        planejar_conclusao_quest_arch(&estado, quest).map_err(|_| StoreError::VersionConflict)?;
    let mut consumo = Vec::with_capacity(plano.len());
    for item in plano {
        let consumido =
            personagem::character_item_consumir(conn, cid, item.slot_no_banco(), item.indice)
                .await
                .map_err(|e| map_erro_sql(&e))?
                .ok_or(StoreError::VersionConflict)?;
        consumo.push(ConsumoDeArch {
            lugar: item.lugar,
            slot: item.slot,
            esperado: consumido.0,
            resultado: consumido.1,
        });
    }
    personagem::character_quest_insert(conn, cid, quest.codigo(), 1, true)
        .await
        .map_err(|e| map_item_error(&e))?;
    let linhas = personagem::character_touch_version(conn, cid)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if linhas != 1 {
        return Err(StoreError::VersionConflict);
    }
    Ok(consumo)
}

pub(super) async fn criar_arch(
    pool: &PgPool,
    session_id: SessionId,
    account_id: AccountId,
    mortal_id: CharacterId,
    novo: &PersonagemNovo,
) -> Result<CriacaoDeArchGravada, StoreError> {
    let mut tx = abrir(pool).await?;
    let resultado = criar_em(&mut tx, session_id, account_id, mortal_id, novo).await;
    let gravada = match resultado {
        Ok(gravada) => gravada,
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(erro);
        }
    };
    confirmar_commit(tx.commit().await)?;
    Ok(gravada)
}

async fn criar_em(
    conn: &mut PgConnection,
    session_id: SessionId,
    account_id: AccountId,
    mortal_id: CharacterId,
    novo: &PersonagemNovo,
) -> Result<CriacaoDeArchGravada, StoreError> {
    let (_sid, aid, _coin) =
        travar_sessao_e_personagem(conn, session_id, account_id, mortal_id).await?;
    let mortal = cid_i64(mortal_id)?;
    let estado = estado_travado(conn, mortal).await?;
    let criacao = validar_criacao_arch(&estado).map_err(|_| StoreError::VersionConflict)?;
    let classe_confere = usize::try_from(novo.classe)
        .ok()
        .and_then(|indice| Classe::TODAS.get(indice).copied())
        == Some(criacao.classe);
    if novo.slot != VAGA_ARCH || novo.nome != estado.nome || !classe_confere {
        return Err(StoreError::VersionConflict);
    }
    let arch_id = inserir_personagem(conn, aid, novo, Some(mortal)).await?;
    inserir_satelites_e_itens(conn, arch_id, novo).await?;
    let mut consumo = Vec::with_capacity(2);
    for slot in [criacao.pedra_slot, criacao.sephirot_slot] {
        let esperado = personagem::character_item_deletar_retornando(conn, mortal, i16::from(slot))
            .await
            .map_err(|e| map_erro_sql(&e))?
            .ok_or(StoreError::VersionConflict)?;
        consumo.push(ConsumoDeArch {
            lugar: LugarDoItemArch::Equipamento,
            slot,
            esperado,
            resultado: None,
        });
    }
    let linhas = personagem::character_touch_version(conn, mortal)
        .await
        .map_err(|e| map_erro_sql(&e))?;
    if linhas != 1 {
        return Err(StoreError::VersionConflict);
    }
    let arch_id = u64::try_from(arch_id).map_err(|_| erro_interno())?;
    Ok(CriacaoDeArchGravada {
        arch_id: CharacterId::novo(arch_id),
        consumo,
    })
}
