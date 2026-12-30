//! Alvo `unidade` — catálogo, skills, quests, tick determinístico e guardas de camada, tudo em memória.
//!
//! O crate não abre socket nem banco; a guarda da `C6` lê `src/` e `Cargo.toml` com `std::fs`.
//! Os assuntos ficam em `tests/unidade/` e entram por `#[path] mod`; o Cargo descobre este arquivo
//! e o `Cargo.toml` não tem `[[test]]`.
//!
//! Contrato e integração do `wyd-core` não existem como alvo porque a fronteira do crate é a API
//! pública exercitada aqui. Quando um cenário precisar de `wyd-server` ou de banco, ele pertence ao
//! sistema que compõe os dois, não a este crate.

#[path = "unidade/arch.rs"]
mod arch;

#[path = "unidade/classes.rs"]
mod classes;

#[path = "unidade/combate.rs"]
mod combate;

#[path = "unidade/guardas.rs"]
mod guardas;

#[path = "unidade/party_trade.rs"]
mod party_trade;

#[path = "unidade/portas.rs"]
mod portas;

#[path = "unidade/sessao.rs"]
mod sessao;

#[path = "unidade/skills_quests.rs"]
mod skills_quests;

#[path = "unidade/tick.rs"]
mod tick;
