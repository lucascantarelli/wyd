//! Tradução de erro do driver para o erro tipado do contrato C4.

use sqlx::postgres::PgDatabaseError;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

/// Traduz falha de comando/transação para `StoreError`, sem vazar constraint ou SQLSTATE.
pub(super) fn map_erro_sql(error: &sqlx::Error) -> StoreError {
    if let Some(db) = error.as_database_error() {
        let codigo = db.code();
        let restricao = db
            .try_downcast_ref::<PgDatabaseError>()
            .and_then(PgDatabaseError::constraint);
        return map_codigo(codigo.as_deref(), restricao);
    }
    match error {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            StoreError::Unavailable { retryable: true }
        }
        _ => StoreError::Unavailable { retryable: false },
    }
}

fn map_codigo(codigo: Option<&str>, restricao: Option<&str>) -> StoreError {
    match codigo {
        Some("23505") => match restricao {
            Some("ux_session_viva_por_conta" | "ux_session_viva_por_personagem") => {
                StoreError::InvariantViolation(InvariantViolation::AlreadyLive)
            }
            Some("ux_character_nome" | "ux_character_nome_arch") => {
                StoreError::InvariantViolation(InvariantViolation::CharacterNameTaken)
            }
            Some("ux_character_vaga") => {
                StoreError::InvariantViolation(InvariantViolation::CharacterSlotTaken)
            }
            _ => StoreError::InvariantViolation(InvariantViolation::Other),
        },
        Some("23503") => match restricao {
            Some("fk_session_canal") => {
                StoreError::InvariantViolation(InvariantViolation::ChannelNotFound)
            }
            Some("fk_session_character") => {
                StoreError::InvariantViolation(InvariantViolation::CharacterNotAvailable)
            }
            _ => StoreError::InvariantViolation(InvariantViolation::Other),
        },
        Some("23514") => match restricao {
            Some("ck_session_motivo") => {
                StoreError::InvariantViolation(InvariantViolation::InvalidReleaseReason)
            }
            Some("ck_session_canal") => {
                StoreError::InvariantViolation(InvariantViolation::ChannelNotFound)
            }
            Some("ck_character_posicao" | "ck_character_posicao_faixa") => {
                StoreError::InvariantViolation(InvariantViolation::InvalidPosition)
            }
            Some("ck_character_last_city") => {
                StoreError::InvariantViolation(InvariantViolation::InvalidLastCity)
            }
            _ => StoreError::InvariantViolation(InvariantViolation::Other),
        },
        Some("23502" | "22003" | "22P02") => {
            StoreError::InvariantViolation(InvariantViolation::Other)
        }
        Some("40001" | "40P01" | "55P03" | "57014" | "53300" | "57P01" | "57P03") => {
            StoreError::Unavailable { retryable: true }
        }
        Some("42501") => StoreError::Unavailable { retryable: false },
        Some(codigo) if codigo.starts_with("08") => StoreError::Unavailable { retryable: true },
        Some(_) | None => StoreError::Unavailable { retryable: false },
    }
}

/// Falha depois de enviar o `COMMIT` não prova se a transação foi aplicada.
pub(super) fn confirmar_commit<E>(resultado: Result<(), E>) -> Result<(), StoreError> {
    resultado.map_err(|_| StoreError::CommitUncertain)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sessao_viva_duplicada_vira_already_live() {
        for restricao in [
            "ux_session_viva_por_conta",
            "ux_session_viva_por_personagem",
        ] {
            assert_eq!(
                map_codigo(Some("23505"), Some(restricao)),
                StoreError::InvariantViolation(InvariantViolation::AlreadyLive)
            );
        }
        assert_eq!(
            map_codigo(Some("23505"), Some("outra")),
            StoreError::InvariantViolation(InvariantViolation::Other)
        );
    }

    #[test]
    fn colisoes_de_personagem_tem_erro_especifico() {
        for restricao in ["ux_character_nome", "ux_character_nome_arch"] {
            assert_eq!(
                map_codigo(Some("23505"), Some(restricao)),
                StoreError::InvariantViolation(InvariantViolation::CharacterNameTaken),
                "{restricao}"
            );
        }
        assert_eq!(
            map_codigo(Some("23505"), Some("ux_character_vaga")),
            StoreError::InvariantViolation(InvariantViolation::CharacterSlotTaken)
        );
    }

    #[test]
    fn constraints_de_canal_e_motivo_tem_motivo_especifico() {
        assert_eq!(
            map_codigo(Some("23503"), Some("fk_session_canal")),
            StoreError::InvariantViolation(InvariantViolation::ChannelNotFound)
        );
        assert_eq!(
            map_codigo(Some("23514"), Some("ck_session_canal")),
            StoreError::InvariantViolation(InvariantViolation::ChannelNotFound)
        );
        assert_eq!(
            map_codigo(Some("23514"), Some("ck_session_motivo")),
            StoreError::InvariantViolation(InvariantViolation::InvalidReleaseReason)
        );
        assert_eq!(
            map_codigo(Some("23503"), Some("fk_session_character")),
            StoreError::InvariantViolation(InvariantViolation::CharacterNotAvailable)
        );
        assert_eq!(
            map_codigo(Some("23503"), Some("fk_session_account")),
            StoreError::InvariantViolation(InvariantViolation::Other)
        );
        for restricao in ["ck_character_posicao", "ck_character_posicao_faixa"] {
            assert_eq!(
                map_codigo(Some("23514"), Some(restricao)),
                StoreError::InvariantViolation(InvariantViolation::InvalidPosition)
            );
        }
        assert_eq!(
            map_codigo(Some("23514"), Some("ck_character_last_city")),
            StoreError::InvariantViolation(InvariantViolation::InvalidLastCity)
        );
    }

    #[test]
    fn conexao_tempo_e_concorrencia_sao_retentaveis() {
        for codigo in [
            "08000", "08006", "40001", "40P01", "55P03", "57014", "57P01",
        ] {
            assert_eq!(
                map_codigo(Some(codigo), None),
                StoreError::Unavailable { retryable: true },
                "{codigo}"
            );
        }
    }

    #[test]
    fn permissao_codigo_desconhecido_e_falha_sem_sqlstate_nao_sao_retentaveis() {
        assert_eq!(
            map_codigo(Some("42501"), None),
            StoreError::Unavailable { retryable: false }
        );
        assert_eq!(
            map_codigo(Some("XX000"), None),
            StoreError::Unavailable { retryable: false }
        );
        assert_eq!(
            map_codigo(None, None),
            StoreError::Unavailable { retryable: false }
        );
        for erro in [
            sqlx::Error::RowNotFound,
            sqlx::Error::Protocol(String::from("protocolo")),
        ] {
            assert_eq!(
                map_erro_sql(&erro),
                StoreError::Unavailable { retryable: false },
                "{erro:?}"
            );
        }
        for erro in [
            sqlx::Error::PoolTimedOut,
            sqlx::Error::PoolClosed,
            sqlx::Error::Io(std::io::Error::from(std::io::ErrorKind::ConnectionReset)),
        ] {
            assert_eq!(
                map_erro_sql(&erro),
                StoreError::Unavailable { retryable: true },
                "{erro:?}"
            );
        }
    }

    #[test]
    fn falha_no_commit_vira_commit_uncertain() {
        assert_eq!(confirmar_commit::<()>(Ok(())), Ok(()));
        assert_eq!(
            confirmar_commit::<()>(Err(())),
            Err(StoreError::CommitUncertain)
        );
    }
}
