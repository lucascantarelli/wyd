//! DDL e validação de forma do ledger `public.schema_migrations`.

use super::{helpers, query_error, row_shape};
use crate::migracao::porta::historico::ErroHistorico;
use sqlx::{PgPool, Row};
use std::collections::HashMap;

pub(super) const LEDGER_DDL: &str = r#"
CREATE TABLE public.schema_migrations (
    version    INTEGER     PRIMARY KEY,
    slug       TEXT        NOT NULL,
    checksum   TEXT        NOT NULL,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ck_schema_migrations_version  CHECK (version > 0),
    CONSTRAINT ck_schema_migrations_checksum CHECK (checksum ~ '^[0-9a-f]{64}$')
)
"#;

pub(super) async fn ledger_exists(pool: &PgPool) -> Result<bool, ErroHistorico> {
    let found: Option<String> =
        sqlx::query_scalar("SELECT to_regclass('public.schema_migrations')::text")
            .fetch_one(pool)
            .await
            .map_err(query_error)?;
    Ok(found.is_some())
}

pub(super) async fn validate_ledger_shape(pool: &PgPool) -> Result<(), ErroHistorico> {
    let rows = sqlx::query(
        "SELECT column_name::text, data_type::text, is_nullable::text
           FROM information_schema.columns
          WHERE table_schema = 'public' AND table_name = 'schema_migrations'",
    )
    .fetch_all(pool)
    .await
    .map_err(query_error)?;
    if rows.len() != 4 {
        return Err(helpers::shape(
            "schema_migrations precisa ter exatamente 4 colunas",
        ));
    }

    let expected = [
        ("version", "integer", false),
        ("slug", "text", false),
        ("checksum", "text", false),
        ("applied_at", "timestamp with time zone", false),
    ];
    let mut found: HashMap<String, (String, bool)> = HashMap::new();
    for row in rows {
        let name: String = row.try_get("column_name").map_err(row_shape)?;
        let tipo: String = row.try_get("data_type").map_err(row_shape)?;
        let nullable: String = row.try_get("is_nullable").map_err(row_shape)?;
        found.insert(name, (tipo, nullable == "YES"));
    }
    for (name, tipo, nullable) in expected {
        match found.get(name) {
            Some((actual_type, actual_nullable))
                if actual_type == tipo && *actual_nullable == nullable => {}
            _ => {
                return Err(helpers::shape(&format!(
                    "coluna {name} divergente: esperado {tipo} not null={nullable}"
                )))
            }
        }
    }

    let constraints = sqlx::query(
        "SELECT c.conname::text, c.contype::text, pg_get_constraintdef(c.oid)::text
           FROM pg_constraint c
           JOIN pg_class t ON t.oid = c.conrelid
           JOIN pg_namespace n ON n.oid = t.relnamespace
          WHERE n.nspname = 'public' AND t.relname = 'schema_migrations'",
    )
    .fetch_all(pool)
    .await
    .map_err(query_error)?;
    let mut by_name: HashMap<String, (String, String)> = HashMap::new();
    for row in constraints {
        let name: String = row.try_get(0).map_err(row_shape)?;
        let tipo: String = row.try_get(1).map_err(row_shape)?;
        let definition: String = row.try_get(2).map_err(row_shape)?;
        by_name.insert(name, (tipo, definition));
    }
    let Some((pk_type, pk_def)) = by_name.get("schema_migrations_pkey") else {
        return Err(helpers::shape(
            "falta a chave primária schema_migrations_pkey",
        ));
    };
    if pk_type != "p" || !pk_def.contains("version") {
        return Err(helpers::shape(
            "schema_migrations_pkey não é PRIMARY KEY (version)",
        ));
    }
    for name in [
        "ck_schema_migrations_version",
        "ck_schema_migrations_checksum",
    ] {
        let Some((constraint_type, _)) = by_name.get(name) else {
            return Err(helpers::shape(&format!("falta a constraint {name}")));
        };
        if constraint_type != "c" {
            return Err(helpers::shape(&format!("{name} não é CHECK")));
        }
    }
    Ok(())
}
