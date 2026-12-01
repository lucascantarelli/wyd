//! `wyd-admin` — administração por HTTP/JSON interno (contrato C4).
//!
//! Estrutura criada em 2026-11-26. A fronteira é do plano em
//! `planejamento-1.0.0/wyd-admin/`. A autenticação de serviço (ADM-02), a
//! idempotência com consulta de ação (ADM-03) e a moderação de conta (ADM-04) já
//! têm código; as demais ações, o banco e o cliente do `wyd-server` continuam
//! reservas e ganham código com a página dona aceita (`AGENTS.md` §5, item 1).
//! A persistência de idempotência (`ops.idempotency_record`, `0033`) e de
//! moderação (`game.account_moderation` + `ops.audit_log`) está pendente de banco.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod acoes;
pub mod auth;
pub mod banco;
pub mod contrato;
pub mod http;
pub mod idempotencia;
pub mod server;
