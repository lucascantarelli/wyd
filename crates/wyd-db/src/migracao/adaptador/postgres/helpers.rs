use super::*;
use crate::migracao::porta::historico::ErroHistorico;
use crate::migracao::porta::trava::ErroTrava;
use crate::migracao::porta::unidade_de_trabalho::ErroSql;

pub(crate) fn shape(detail: &str) -> ErroHistorico {
    ErroHistorico::Shape {
        detail: detail.to_owned(),
    }
}

pub(crate) fn query_error(error: sqlx::Error) -> ErroHistorico {
    ErroHistorico::Query {
        detail: format!("{error}"),
    }
}

pub(crate) fn row_shape(error: sqlx::Error) -> ErroHistorico {
    shape(&format!("linha do ledger inválida: {error}"))
}

pub(crate) fn sql_error(error: sqlx::Error) -> ErroSql {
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
            ErroSql::Position {
                sqlstate,
                message,
                position: Some(position),
            }
        } else {
            ErroSql::Server { sqlstate, message }
        }
    } else {
        ErroSql::Server {
            sqlstate: None,
            message: "falha de SQL".to_owned(),
        }
    }
}

pub(crate) fn row_sql_error(error: sqlx::Error) -> ErroSql {
    ErroSql::Server {
        sqlstate: None,
        message: error.to_string(),
    }
}

pub(crate) fn lock_error(error: sqlx::Error) -> ErroTrava {
    ErroTrava::Query {
        detail: error.to_string(),
    }
}
