//! Alvo `contrato` — o que o launcher aceita, conferido contra fixture, golden ou schema.
//!
//! Nenhum destes testes abre processo, socket ou porta; o que eles leem é arquivo versionado:
//! a assinatura de `tests/fixtures/assinatura/`, o manifesto válido, o `serverlist.bin` do
//! gerador de referência e o JSON Schema publicado do manifesto.
//!
//! Os assuntos ficam em `tests/contrato/`.

#[path = "contrato/assinatura.rs"]
mod assinatura;

#[path = "contrato/manifesto.rs"]
mod manifesto;

#[path = "contrato/schema.rs"]
mod schema;

#[path = "contrato/serverlist_golden.rs"]
mod serverlist_golden;
