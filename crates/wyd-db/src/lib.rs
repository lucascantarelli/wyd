//! Crate do `wyd-db`: runner de migrations e provisionamento de papéis do WYD 0.1.0.
//!
//! Só existe aqui o que tem página `aceita` no planejamento — invariante §5.1 de
//! `AGENTS.md`. Hoje: `dsn` (página `src/dsn.md`, aceita em 2026-11-24),
//! `migrate` e a fachada de `provision` (páginas aceitas em 2026-11-24), `identidade`
//! (`WYDDB-004`) e as camadas `porta`/`adaptador`/`dominio`/`aplicacao` (paginas
//! `src/porta/*`, `src/adaptador/*`, `src/dominio/*` e `src/aplicacao/*`, aceitas
//! em 2026-12-02); a arvore completa esta em
//! `docs/guia-desenvolvedor/mapa-do-crate.md`.

#![deny(missing_docs)]

pub mod adaptador;
pub mod aplicacao;
pub mod dominio;
pub mod dsn;
pub mod erro;
pub mod identidade;
pub mod migracao;
pub mod modelo;
pub mod pool;
pub mod porta;
pub mod provisionamento;

/// Maior versão da série viva de migrations do crate.
pub const SCHEMA_VERSION: u32 = 38;
