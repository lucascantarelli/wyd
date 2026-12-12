//! Alvo `contrato` — envelope, autenticação, idempotência, ações e leitura.
//!
//! Os cenários sem banco saíram de `src/contrato/` (`P1`): src volta a ter só
//! produção, e o dublê de repositório mora aqui.

#[path = "contrato/acoes.rs"]
mod acoes;

#[path = "contrato/autenticacao.rs"]
mod autenticacao;

#[path = "contrato/envelope.rs"]
mod envelope;

#[path = "contrato/idempotencia.rs"]
mod idempotencia;

#[path = "contrato/leitura.rs"]
mod leitura;
