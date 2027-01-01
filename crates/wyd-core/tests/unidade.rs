//! Alvo `unidade` — catálogo, skills, quests e tick determinístico, tudo em memória.
//!
//! O crate não abre socket nem banco; as guardas da `C6` ficam no alvo `qualidade`.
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
