//! Tipos de valor e erro do lote de save do personagem.

use sqlx::postgres::PgDatabaseError;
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

pub(super) fn unavailable(error: sqlx::Error) -> SaveError {
    SaveError::Unavailable {
        detail: crate::migracao::erro::redigir_dsn(&error.to_string()),
    }
}

pub(super) fn invariant(character_id: i64, error: sqlx::Error) -> SaveError {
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

pub(super) fn missing_child(character_id: i64, tabela: &str) -> SaveError {
    SaveError::Invariant {
        character_id,
        detail: format!("linha 1:1 ausente em {tabela}"),
    }
}
