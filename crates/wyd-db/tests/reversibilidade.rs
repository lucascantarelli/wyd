//! Alvo `reversibilidade` — o ciclo `up → down → up` da série, em PostgreSQL 17.
//!
//! Roda na base local preparada com os papéis (`WYD_DB_TEST_URL` ou
//! `WYD_DB_TEST_CONTAINER`). Cada teste executa o ciclo inteiro dentro de uma
//! transação e termina em `ROLLBACK`, então não exige base vazia nem recria base.

#[path = "reversibilidade/reversibilidade_pg.rs"]
mod reversibilidade_pg;
