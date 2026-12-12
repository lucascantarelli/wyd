use super::*;
use crate::migracao::porta::historico::LedgerError;
use crate::migracao::porta::trava::LockError;
use crate::migracao::porta::unidade_de_trabalho::SqlError;

pub(crate) fn shape(detail: &str) -> LedgerError {
    LedgerError::Shape {
        detail: detail.to_owned(),
    }
}

pub(crate) fn query_error(error: sqlx::Error) -> LedgerError {
    LedgerError::Query {
        detail: format!("{error}"),
    }
}

pub(crate) fn row_shape(error: sqlx::Error) -> LedgerError {
    shape(&format!("linha do ledger inválida: {error}"))
}

pub(crate) fn sql_error(error: sqlx::Error) -> SqlError {
    if let Some(db) = error.as_database_error() {
        let sqlstate = db.code().map(|code| code.into_owned());
        let message = db.message().to_owned();
        let position =
            db.try_downcast_ref::<PgDatabaseError>()
                .and_then(|pg| match pg.position() {
                    Some(PgErrorPosition::Original(position)) => u32::try_from(position).ok(),
                    Some(PgErrorPosition::Internal { position, .. }) => {
                        u32::try_from(position).ok()
                    }
                    None => None,
                });
        if let Some(position) = position {
            SqlError::Position {
                sqlstate,
                message,
                position: Some(position),
            }
        } else {
            SqlError::Server { sqlstate, message }
        }
    } else {
        SqlError::Server {
            sqlstate: None,
            message: "falha de SQL".to_owned(),
        }
    }
}

pub(crate) fn row_sql_error(error: sqlx::Error) -> SqlError {
    SqlError::Server {
        sqlstate: None,
        message: error.to_string(),
    }
}

pub(crate) fn lock_error(error: sqlx::Error) -> LockError {
    LockError::Query {
        detail: error.to_string(),
    }
}
