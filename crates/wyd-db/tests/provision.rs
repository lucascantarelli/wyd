//! Alvo `provision` — provisionamento dos seis papéis contra PostgreSQL real.
//!
//! Alvo único do estado "cluster sem papéis": o alvo cria, confere e remove os
//! papéis do `render()`, então os outros alvos de banco, que conectam com esses
//! papéis, não podem rodar no mesmo job.

#[path = "provision/provision_pg.rs"]
mod provision_pg;
