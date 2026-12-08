//! Alvo `unidade` — camadas puras do crate, sem PostgreSQL.
//!
//! Reúne os testes de unidade das peças que não têm SQL: versão, slug, checksum,
//! parser de arquivo, série de migrations, DSN, configuração, erros, fonte de
//! disco, fila de save, flush de shutdown e validação de grant. As bordas de
//! banco (`PgAdapter`, `PgProvisionAdapter`, repositório) continuam nos alvos de
//! sistema; aqui só entra o que roda sem `DATABASE_URL`.

#[path = "identidade.rs"]
mod identidade;

#[path = "migrate.rs"]
mod migrate;

#[path = "repo.rs"]
mod repo;
