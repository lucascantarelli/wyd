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
//! jogo. O cliente do `wyd-server` fala HTTP/JSON síncrono com ack e prazo de 1,5 s
//! sobre **mTLS obrigatório** (`ADR-OPS-0022`): as URLs `https://` vêm de
//! `WYD_SERVER_CONTROL_URLS`, o segredo de `WYD_SERVER_CONTROL_TOKEN` e o material do
//! cliente de `WYD_SERVER_CONTROL_TLS_CA`, `_CLIENT_CERT` e `_CLIENT_KEY`.
//! Material ausente ou inválido derruba o boot; handshake recusado vira `503`.
//!
//! Desde a fatia `G1` (`proposta-gateway-central.md`) o processo também é o **gateway de leitura**
//! do portal: `GET /stats`, `/news`, `/guides`, `/ranking`, `/launcher`, `/items/{item_index}`,
//! `/maps`, `/search` e `/characters/{id}/armory` servem o conteúdo público, e o BFF não abre mais
//! pool para esses objetos. Criar e ler seguem papéis distintos: `0039` só concede `SELECT` ao
//! `wyd_admin`, que continua sem escrita em `portal`.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod adaptadores;
pub mod aplicacao;
pub mod bootstrap;
pub mod dominio;
pub mod infra;
