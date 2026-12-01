//! `wyd-admin` — administração por HTTP/JSON interno (contrato C4).
//!
//! A fronteira é do plano em `planejamento-1.0.0/wyd-admin/`. A autenticação de
//! serviço (ADM-02), a idempotência (ADM-03), a moderação de conta (ADM-04), o
//! ajuste de carteira (ADM-05), a configuração de canal (ADM-06), o imposto de
//! cidade e o preço de item (ADM-07), a custódia de item do mercado (ADM-10) e a
//! camada de banco (`sqlx`, pool e transação) têm código. O pool usa
//! `WYD_DB_URL_ADMIN` no papel `wyd_admin`; a idempotência
//! (`0033`), a moderação (`game.account_moderation` + `ops.audit_log`), a
//! carteira (`game.account_wallet` + `game.account_ledger` + `ops.audit_log`), a
//! configuração de canal (`game.server_channel` + `ops.audit_log`), o imposto e
//! o preço (`game.city`/`game.item_price` + `ops.audit_log`) e a custódia
//! (`game.character_item` + `game.market_escrow` + `ops.audit_log`) são
//! persistidas na mesma transação. As ações restantes e o cliente do
//! `wyd-server` continuam reservas e ganham código com a página dona aceita
//! (`AGENTS.md` §5, item 1).

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod acoes;
pub mod auth;
pub mod banco;
pub mod contrato;
pub mod http;
pub mod idempotencia;
pub mod server;
