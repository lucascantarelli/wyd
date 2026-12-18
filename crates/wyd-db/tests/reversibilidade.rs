//! Alvo `reversibilidade` — o ciclo `up → down → up` da série, em PostgreSQL 17.
//!
//! Alvo único do estado "base vazia": o ciclo aplica os 39 `up`, grava dado, aplica
//! os 39 `down` e reaplica a série, então o banco precisa começar sem objeto da
//! série. Por isso não compartilha alvo com `sistema`.

#[path = "reversibilidade/reversibilidade_pg.rs"]
mod reversibilidade_pg;
