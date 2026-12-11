//! Alvo `contrato` — a forma da série, o catálogo e as fachadas públicas.
//!
//! Alvo único do nível: o Cargo descobre `tests/contrato.rs`, então o `Cargo.toml`
//! não precisa de bloco `[[test]]`. Nenhum assunto aqui abre conexão: a série e o
//! catálogo são lidos como texto, e as fachadas de `migrate` e `provision` são
//! congeladas em tempo de compilação. Os assuntos ficam em `tests/contrato/`.

#[path = "contrato/contrato_migrations.rs"]
mod contrato_migrations;

#[path = "contrato/contrato_catalogo.rs"]
mod contrato_catalogo;

#[path = "contrato/contrato_api_migrate.rs"]
mod contrato_api_migrate;

#[path = "contrato/contrato_api_provision.rs"]
mod contrato_api_provision;
