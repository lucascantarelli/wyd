//! Alvo `unidade` — catálogo, skills, quests e tick determinístico, tudo em memória.
//!
//! O crate é puro: nenhum alvo abre socket, arquivo ou banco. Os assuntos ficam em `tests/unidade/`
//! e entram por `#[path] mod`; o Cargo descobre este arquivo e o `Cargo.toml` não tem `[[test]]`.
//!
//! Contrato e integração do `wyd-core` não existem como alvo porque a fronteira do crate é a API
//! pública exercitada aqui. Quando um cenário precisar de `wyd-server` ou de banco, ele pertence ao
//! sistema que compõe os dois, não a este crate.

#[path = "unidade/classes.rs"]
mod classes;

#[path = "unidade/combate.rs"]
mod combate;

#[path = "unidade/portas.rs"]
mod portas;

#[path = "unidade/skills_quests.rs"]
mod skills_quests;

#[path = "unidade/tick.rs"]
mod tick;
