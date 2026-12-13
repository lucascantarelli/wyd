//! Domínio do gateway do portal (`G2`/`G4`/`G5`).
//!
//! Regra pura: validação de corpo, formato e desfecho. Nada aqui abre conexão, e o erro é o do
//! envelope C4.

pub mod corpo;
pub mod erro;
pub mod rota;
pub mod rotulo;
