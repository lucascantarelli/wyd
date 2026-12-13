//! Alvo `unidade` — camadas puras do crate, sem PostgreSQL.
//!
//! Reúne os testes de unidade das peças que não têm SQL: versão, slug, checksum,
//! parser de arquivo, série de migrations, DSN, configuração, erros, fonte de
//! disco, fila de save, flush de shutdown e validação de grant. As bordas de
//! banco (`AdaptadorPostgres`, `AdaptadorProvisionamento`, repositório) continuam nos alvos de
//! sistema; aqui só entra o que roda sem `DATABASE_URL`.
//!
//! Alvo único do nível: o Cargo descobre `tests/unidade.rs`, então o `Cargo.toml`
//! não precisa de bloco `[[test]]`. Os assuntos ficam em `tests/unidade/`.

#[path = "unidade/identidade.rs"]
mod identidade;

#[path = "unidade/migrate.rs"]
mod migrate;

#[path = "unidade/repo.rs"]
mod repo;
