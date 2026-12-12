//! Adapter PostgreSQL do provisionamento: lê papéis e aplica `db/roles.sql`.
//!
//! Único lugar do `provision` que conhece `sqlx`; as camadas de cima só veem
//! [`Catalog`] e [`Script`].

use crate::dsn::Dsn;
use crate::migracao::erro::redigir_dsn;
use crate::provisionamento::dominio::observado::ObservedRole;
use crate::provisionamento::porta::{Catalog, CatalogError, Script, ScriptError};
use sqlx::postgres::{PgDatabaseError, PgErrorPosition, PgPoolOptions};
use sqlx::{PgPool, Row};

/// Retrato de `pg_roles` com a membership direta de cada papel.
const PAPEIS: &str = "\
SELECT r.rolname::text AS name,
       r.rolcanlogin AS login,
       COALESCE((SELECT array_agg(m.rolname::text ORDER BY m.rolname)
                   FROM pg_auth_members am
                   JOIN pg_roles m ON m.oid = am.roleid
                  WHERE am.member = r.oid), ARRAY[]::text[]) AS member_of
  FROM pg_roles r
 ORDER BY r.rolname";

/// Pool compartilhado por [`Catalog`] e [`Script`].
pub struct PgProvisionAdapter {
    pool: PgPool,
}

impl PgProvisionAdapter {
    /// Abre o pool a partir da DSN de provisionamento.
    pub async fn from_dsn(dsn: &Dsn) -> Result<Self, CatalogError> {
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(dsn.as_str())
            .await
            .map_err(|error| CatalogError::Connect {
                detail: redigir_dsn(&format!("não foi possível abrir o pool: {error}")),
            })?;
        Ok(Self { pool })
    }

    /// Fecha o pool; chamado pelo binário ao terminar.
    pub async fn close(self) {
        self.pool.close().await;
    }
}

impl Catalog for PgProvisionAdapter {
    async fn observed(&self) -> Result<Vec<ObservedRole>, CatalogError> {
        let rows = sqlx::query(PAPEIS)
            .fetch_all(&self.pool)
            .await
            .map_err(query_error)?;
        let mut papeis = Vec::with_capacity(rows.len());
        for row in rows {
            let name: String = row.try_get("name").map_err(row_error)?;
            let login: bool = row.try_get("login").map_err(row_error)?;
            let member_of: Vec<String> = row.try_get("member_of").map_err(row_error)?;
            papeis.push(ObservedRole {
                name,
                login,
                member_of,
            });
        }
        Ok(papeis)
    }
}

impl Script for PgProvisionAdapter {
    async fn apply(&self, sql: &str) -> Result<(), ScriptError> {
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(script_error)
    }
}

fn query_error(error: sqlx::Error) -> CatalogError {
    CatalogError::Query {
        detail: redigir_dsn(&format!("{error}")),
    }
}

fn row_error(error: sqlx::Error) -> CatalogError {
    CatalogError::Query {
        detail: redigir_dsn(&format!("linha de pg_roles inválida: {error}")),
    }
}

fn script_error(error: sqlx::Error) -> ScriptError {
    let position = error
        .as_database_error()
        .and_then(|db| db.try_downcast_ref::<PgDatabaseError>())
        .and_then(|pg| match pg.position() {
            Some(PgErrorPosition::Original(position)) => u32::try_from(position).ok(),
            Some(PgErrorPosition::Internal { position, .. }) => u32::try_from(position).ok(),
            None => None,
        });
    ScriptError::Query {
        detail: redigir_dsn(&format!("{error}")),
        position,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consulta_le_papeis_e_membership_sem_escrever() {
        assert!(PAPEIS.contains("pg_roles"));
        assert!(PAPEIS.contains("pg_auth_members"));
        assert!(PAPEIS.contains("ORDER BY r.rolname"));
        for proibido in ["INSERT", "UPDATE", "DELETE", "GRANT", "CREATE"] {
            assert!(
                !PAPEIS.to_uppercase().contains(proibido),
                "catálogo não escreve: {proibido}"
            );
        }
    }
}
