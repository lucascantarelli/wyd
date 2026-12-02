//! Save em lote do personagem e flush de shutdown.
//!
//! Página dona: `planejamento-1.0.0/wyd-db/src/transfer/save.md`. Uma transação por lote, CAS na
//! coluna `version` e erro que nomeia o personagem pelo identificador. O lote não inclui campo sem
//! decisão de modelo: `content_version`, `updated_at`, `deleted_at` e inventário ficam de fora.

use crate::repo::pg;
use sqlx::postgres::PgDatabaseError;
use sqlx::PgPool;
use std::future::Future;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use thiserror::Error;

/// Estado de `game.character` que o lote grava.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterFields {
    /// Nível atual.
    pub level: i32,
    /// Experiência acumulada.
    pub exp: i64,
    /// Moeda do personagem.
    pub coin: i64,
    /// Mana mágica.
    pub magic: i32,
    /// Máscara de habilidades aprendidas.
    pub learned_skill_mask: i64,
    /// Bônus de atributos.
    pub score_bonus: i32,
    /// Bônus de especiais.
    pub special_bonus: i32,
    /// Bônus de habilidades.
    pub skill_bonus: i32,
    /// Taxa crítica.
    pub critical: i16,
    /// Mana salva.
    pub save_mana: i16,
}

/// Valores de `game.character_status` no lote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusFields {
    /// Vida atual.
    pub hp: i32,
    /// Mana atual.
    pub mp: i32,
    /// Vida máxima.
    pub hp_max: i32,
    /// Mana máxima.
    pub mp_max: i32,
    /// Pontos de PvP.
    pub pvp_points: i32,
    /// Regeneração de vida.
    pub regen_hp: i16,
    /// Regeneração de mana.
    pub regen_mp: i16,
    /// Resistência a fogo.
    pub resist_fire: i16,
    /// Resistência a gelo.
    pub resist_ice: i16,
    /// Resistência a trovão.
    pub resist_thunder: i16,
    /// Resistência mágica.
    pub resist_magic: i16,
}

/// Valores de `game.character_scores` no lote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoresFields {
    /// Armadura base.
    pub base_ac: i32,
    /// Dano base.
    pub base_damage: i32,
    /// Velocidade de ataque base.
    pub base_attack_run: i16,
    /// Direção base.
    pub base_direction: i16,
    /// Taxa de caos base.
    pub base_chaos_rate: i16,
    /// Força base.
    pub base_str: i16,
    /// Inteligência base.
    pub base_int: i16,
    /// Destreza base.
    pub base_dex: i16,
    /// Constituição base.
    pub base_con: i16,
    /// Armadura corrente.
    pub current_ac: i32,
    /// Dano corrente.
    pub current_damage: i32,
    /// Velocidade de ataque corrente.
    pub current_attack_run: i16,
    /// Direção corrente.
    pub current_direction: i16,
    /// Taxa de caos corrente.
    pub current_chaos_rate: i16,
    /// Força corrente.
    pub current_str: i16,
    /// Inteligência corrente.
    pub current_int: i16,
    /// Destreza corrente.
    pub current_dex: i16,
    /// Constituição corrente.
    pub current_con: i16,
}

/// Valores de `game.character_special` no lote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecialFields {
    /// Primeiro especial.
    pub special_1: i32,
    /// Segundo especial.
    pub special_2: i32,
    /// Terceiro especial.
    pub special_3: i32,
    /// Quarto especial.
    pub special_4: i32,
}

/// Valores de `game.character_short_skill` no lote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortSkillFields {
    /// Primeiro atalho.
    pub slot_1: i16,
    /// Segundo atalho.
    pub slot_2: i16,
    /// Terceiro atalho.
    pub slot_3: i16,
    /// Quarto atalho.
    pub slot_4: i16,
}

/// Lote completo de save do personagem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterSave {
    /// Personagem gravado.
    pub character_id: i64,
    /// Conta dona; faz parte do CAS.
    pub account_id: i64,
    /// Versão lida antes da alteração em memória.
    pub expected_version: i64,
    /// Estado da linha principal.
    pub character: CharacterFields,
    /// Posição atual, quando conhecida; nulo é “não sabe onde está”.
    pub position: Option<(i16, i16)>,
    /// Estado de `character_status`.
    pub status: StatusFields,
    /// Estado de `character_scores`.
    pub scores: ScoresFields,
    /// Estado de `character_special`.
    pub special: SpecialFields,
    /// Estado de `character_short_skill`.
    pub short_skill: ShortSkillFields,
}

/// Resultado de um lote gravado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveReceipt {
    /// Personagem gravado.
    pub character_id: i64,
    /// Versão depois do CAS.
    pub version: i64,
}

/// Falha do lote de save.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SaveError {
    /// O personagem não existe na conta ou foi excluído.
    #[error("personagem {character_id} não existe para a conta {account_id}")]
    NotFound {
        /// Personagem pedido.
        character_id: i64,
        /// Conta do pedido.
        account_id: i64,
    },
    /// A versão esperada não é a vigente.
    #[error(
        "personagem {character_id} em conflito de versão: esperada {expected}, atual {actual}"
    )]
    VersionConflict {
        /// Personagem do lote.
        character_id: i64,
        /// Versão que o chamador leu.
        expected: i64,
        /// Versão vigente no banco.
        actual: i64,
    },
    /// O banco recusou uma constraint ou faltou uma linha 1:1.
    #[error("estado do personagem {character_id} incoerente: {detail}")]
    Invariant {
        /// Personagem do lote.
        character_id: i64,
        /// Constraint nomeada ou linha ausente.
        detail: String,
    },
    /// O driver ou a conexão não confirmaram a operação.
    #[error("banco indisponível: {detail}")]
    Unavailable {
        /// Diagnóstico do driver, com DSN redigida.
        detail: String,
    },
}

fn unavailable(error: sqlx::Error) -> SaveError {
    SaveError::Unavailable {
        detail: crate::migrate::error::redigir_dsn(&error.to_string()),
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

/// Grava o lote inteiro ou nada, com CAS na versão esperada.
///
/// # Errors
///
/// [`SaveError::NotFound`], [`SaveError::VersionConflict`], [`SaveError::Invariant`] e
/// [`SaveError::Unavailable`]; nenhuma variante carrega nome, login ou outro dado pessoal.
pub async fn save_batch(pool: &PgPool, save: &CharacterSave) -> Result<SaveReceipt, SaveError> {
    let row = pg::CharacterSaveRow {
        character_id: save.character_id,
        account_id: save.account_id,
        expected_version: save.expected_version,
        level: save.character.level,
        exp: save.character.exp,
        coin: save.character.coin,
        magic: save.character.magic,
        learned_skill_mask: save.character.learned_skill_mask,
        score_bonus: save.character.score_bonus,
        special_bonus: save.character.special_bonus,
        skill_bonus: save.character.skill_bonus,
        critical: save.character.critical,
        save_mana: save.character.save_mana,
        position: save.position,
    };

    let mut tx = pool.begin().await.map_err(unavailable)?;
    let versao = pg::character_apply_save(&mut tx, &row)
        .await
        .map_err(|error| invariant(save.character_id, error))?;
    let Some(versao) = versao else {
        let atual = pg::character_version(&mut tx, save.character_id, save.account_id)
            .await
            .map_err(unavailable)?;
        return match atual {
            Some(actual) => Err(SaveError::VersionConflict {
                character_id: save.character_id,
                expected: save.expected_version,
                actual,
            }),
            None => Err(SaveError::NotFound {
                character_id: save.character_id,
                account_id: save.account_id,
            }),
        };
    };

    let status = pg::character_status_update(
        &mut tx,
        save.character_id,
        &pg::StatusSaveRow {
            hp: save.status.hp,
            mp: save.status.mp,
            hp_max: save.status.hp_max,
            mp_max: save.status.mp_max,
            pvp_points: save.status.pvp_points,
            regen_hp: save.status.regen_hp,
            regen_mp: save.status.regen_mp,
            resist_fire: save.status.resist_fire,
            resist_ice: save.status.resist_ice,
            resist_thunder: save.status.resist_thunder,
            resist_magic: save.status.resist_magic,
        },
    )
    .await
    .map_err(|error| invariant(save.character_id, error))?;
    if status == 0 {
        return Err(missing_child(save.character_id, "game.character_status"));
    }
    let scores = pg::character_scores_update(
        &mut tx,
        save.character_id,
        &pg::ScoresSaveRow {
            base_ac: save.scores.base_ac,
            base_damage: save.scores.base_damage,
            base_attack_run: save.scores.base_attack_run,
            base_direction: save.scores.base_direction,
            base_chaos_rate: save.scores.base_chaos_rate,
            base_str: save.scores.base_str,
            base_int: save.scores.base_int,
            base_dex: save.scores.base_dex,
            base_con: save.scores.base_con,
            current_ac: save.scores.current_ac,
            current_damage: save.scores.current_damage,
            current_attack_run: save.scores.current_attack_run,
            current_direction: save.scores.current_direction,
            current_chaos_rate: save.scores.current_chaos_rate,
            current_str: save.scores.current_str,
            current_int: save.scores.current_int,
            current_dex: save.scores.current_dex,
            current_con: save.scores.current_con,
        },
    )
    .await
    .map_err(|error| invariant(save.character_id, error))?;
    if scores == 0 {
        return Err(missing_child(save.character_id, "game.character_scores"));
    }
    let special = pg::character_special_update(
        &mut tx,
        save.character_id,
        &pg::SpecialSaveRow {
            special_1: save.special.special_1,
            special_2: save.special.special_2,
            special_3: save.special.special_3,
            special_4: save.special.special_4,
        },
    )
    .await
    .map_err(|error| invariant(save.character_id, error))?;
    if special == 0 {
        return Err(missing_child(save.character_id, "game.character_special"));
    }
    let atalhos = pg::character_short_skill_update(
        &mut tx,
        save.character_id,
        &pg::ShortSkillSaveRow {
            slot_1: save.short_skill.slot_1,
            slot_2: save.short_skill.slot_2,
            slot_3: save.short_skill.slot_3,
            slot_4: save.short_skill.slot_4,
        },
    )
    .await
    .map_err(|error| invariant(save.character_id, error))?;
    if atalhos == 0 {
        return Err(missing_child(
            save.character_id,
            "game.character_short_skill",
        ));
    }

    tx.commit().await.map_err(unavailable)?;
    Ok(SaveReceipt {
        character_id: save.character_id,
        version: versao,
    })
}

/// Falha de enfileiramento do lote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EnqueueError {
    /// O shutdown já parou de aceitar trabalho.
    #[error("fila de save fechada para novo trabalho")]
    Closed,
}

struct QueueState {
    pending: Vec<CharacterSave>,
    accepting: bool,
    closed: bool,
}

/// Fila de lotes em memória; o shutdown para a entrada, drena e só então fecha.
pub struct SaveQueue {
    state: Mutex<QueueState>,
}

impl Default for SaveQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl SaveQueue {
    /// Cria a fila aberta e vazia.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Mutex::new(QueueState {
                pending: Vec::new(),
                accepting: true,
                closed: false,
            }),
        }
    }

    /// Enfileira um lote enquanto a fila aceita trabalho.
    ///
    /// # Errors
    ///
    /// [`EnqueueError::Closed`] depois do início do shutdown.
    pub fn enqueue(&self, save: CharacterSave) -> Result<(), EnqueueError> {
        let mut state = self.state.lock().expect("fila de save sem poison");
        if !state.accepting || state.closed {
            return Err(EnqueueError::Closed);
        }
        state.pending.push(save);
        Ok(())
    }

    /// `true` enquanto a fila aceita lote novo.
    #[must_use]
    pub fn is_accepting(&self) -> bool {
        self.state
            .lock()
            .expect("fila de save sem poison")
            .accepting
    }

    /// `true` depois do flush, quando a fila não aceita mais nada.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.state.lock().expect("fila de save sem poison").closed
    }

    fn take_batch(&self) -> Vec<CharacterSave> {
        let mut state = self.state.lock().expect("fila de save sem poison");
        state.accepting = false;
        std::mem::take(&mut state.pending)
    }

    fn close(&self) {
        let mut state = self.state.lock().expect("fila de save sem poison");
        state.closed = true;
        state.accepting = false;
    }
}

/// Relatório do shutdown: o que foi gravado, o que foi descartado e o que ficou pendente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownReport {
    /// Lotes gravados com sucesso.
    pub flushed: usize,
    /// Lotes descartados explicitamente (erro ou prazo).
    pub discarded: usize,
    /// Entregas ainda `pending` na fila de entrega.
    pub deliveries_pending: i64,
    /// `true` quando o prazo configurado foi esgotado.
    pub timed_out: bool,
}

impl ShutdownReport {
    /// Texto do log final, com as três contagens.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "shutdown: {} lote(s) gravado(s), {} descartado(s), {} entrega(s) pendente(s)",
            self.flushed, self.discarded, self.deliveries_pending
        )
    }
}

/// Para de aceitar, grava o lote em voo e fecha a fila, respeitando o prazo do chamador.
///
/// O prazo é o que a operação já tem configurado; o crate não fixa número. Cada lote que falha ou
/// estoura entra em `discarded` — descarte explícito, nunca silencioso.
pub async fn shutdown<F, Fut, E>(
    queue: &SaveQueue,
    prazo: Duration,
    mut write: F,
    deliveries_pending: i64,
) -> ShutdownReport
where
    F: FnMut(CharacterSave) -> Fut,
    Fut: Future<Output = Result<SaveReceipt, E>>,
{
    let lote = queue.take_batch();
    let inicio = Instant::now();
    let mut flushed = 0;
    let mut discarded = 0;
    let mut timed_out = false;

    for save in lote {
        let Some(restante) = prazo.checked_sub(inicio.elapsed()) else {
            discarded += 1;
            timed_out = true;
            continue;
        };
        if restante.is_zero() {
            discarded += 1;
            timed_out = true;
            continue;
        }
        match tokio::time::timeout(restante, write(save)).await {
            Ok(Ok(_)) => flushed += 1,
            Ok(Err(_)) => discarded += 1,
            Err(_) => {
                discarded += 1;
                timed_out = true;
            }
        }
    }

    queue.close();
    ShutdownReport {
        flushed,
        discarded,
        deliveries_pending,
        timed_out,
    }
}
