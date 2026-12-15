//! Alvo `contrato` — o que o launcher aceita, conferido contra fixture, golden ou schema.
//!
//! Nenhum destes testes abre processo, socket ou porta; o que eles leem é arquivo versionado:
//! a assinatura de `tests/fixtures/assinatura/`, o manifesto válido, o `serverlist.bin` do
//! gerador de referência e o JSON Schema publicado do manifesto.
//!
//! Os assuntos ficam em `tests/contrato/`.

#[path = "contrato/adaptadores.rs"]
mod adaptadores;

#[path = "contrato/aplicacao.rs"]
mod aplicacao;

#[path = "contrato/assinatura.rs"]
mod assinatura;

#[path = "contrato/config_jogo.rs"]
mod config_jogo;

#[path = "contrato/importacao.rs"]
mod importacao;

#[path = "contrato/interface.rs"]
mod interface;

#[path = "contrato/manifesto.rs"]
mod manifesto;

#[path = "contrato/modelo_dominio.rs"]
mod modelo_dominio;

#[path = "contrato/schema.rs"]
mod schema;

#[path = "contrato/serverlist_golden.rs"]
mod serverlist_golden;
