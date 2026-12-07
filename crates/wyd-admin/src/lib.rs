//! `wyd-admin` — administração por HTTP/JSON interno (contrato C4).
//!
//! A fronteira é do plano em `planejamento-0.1.0/wyd-admin/`. A autenticação de
//! serviço (ADM-02), a idempotência (ADM-03), a moderação de conta (ADM-04), o
//! ajuste de carteira (ADM-05), a configuração de canal (ADM-06), o imposto de
//! cidade e o preço de item (ADM-07), o kick e o broadcast (ADM-08), a custódia
//! de item do mercado (ADM-10), o log estruturado sem PII (ADM-09) e a camada de
//! banco (`sqlx`, pool e transação) têm código. O pool usa `WYD_DB_URL_ADMIN` no papel `wyd_admin`; a
//! idempotência (`0033`), a moderação (`game.account_moderation` +
//! `ops.audit_log`), a carteira (`game.account_wallet` + `game.account_ledger` +
//! `ops.audit_log`), a configuração de canal (`game.server_channel` +
//! `ops.audit_log`), o imposto e o preço (`game.city`/`game.item_price` +
//! `ops.audit_log`), o kick (`game.session` + `ops.audit_log`) e a custódia
//! (`game.character_item` + `game.market_escrow` + `ops.audit_log`) são
//! persistidas na mesma transação. O broadcast audita sem escrever tabela de
//! jogo. O cliente do `wyd-server` fala HTTP síncrono com ack e prazo de 1,5 s
//! (`server`); as URLs vêm de `WYD_SERVER_CONTROL_URLS` e o segredo de
//! `WYD_SERVER_CONTROL_TOKEN`.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod acoes;
pub mod auth;
pub mod banco;
pub mod contrato;
pub mod http;
pub mod idempotencia;
pub mod observabilidade;
pub mod server;
