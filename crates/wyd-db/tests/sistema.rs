//! Alvo `sistema` — schema, papéis e matriz contra a base migrada.
//!
//! Alvo único de um estado de banco: base migrada com os papéis criados. O Cargo
//! descobre `tests/sistema.rs`, então o `Cargo.toml` não precisa de bloco `[[test]]`.
//!
//! Os outros estados têm alvo próprio, para o CI rodar um alvo por job:
//!
//! - `tests/reversibilidade.rs` — base vazia, ciclo `up → down → up`;
//! - `tests/provision.rs` — cluster **sem** papéis, porque cria e remove os seis;
//! - `tests/runner.rs` — `WYD_DB_TEST_URL` com o papel `wyd_migrator`.

// Suporte compartilhado, carregado uma vez neste alvo. Um `mod` por assunto apontando para o mesmo
// arquivo faria o clippy `duplicate_mod` avisar e compilaria duas cópias no mesmo binário.
#[path = "comum/mod.rs"]
mod comum;

#[path = "comum/pg.rs"]
mod pg;

#[path = "comum/factory.rs"]
mod factory;

#[path = "sistema/sistema_pg.rs"]
mod sistema_pg;

#[path = "sistema/sistema_sessoes.rs"]
mod sistema_sessoes;

#[path = "sistema/sistema_requisitos.rs"]
mod sistema_requisitos;

#[path = "sistema/sistema_stack_caps.rs"]
mod sistema_stack_caps;

#[path = "sistema/core_repository.rs"]
mod core_repository;

#[path = "sistema/personagem_criacao.rs"]
mod personagem_criacao;
