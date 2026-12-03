//! `wyd-net` — transporte, sessão, roteamento, validação e backpressure.
//!
//! Estrutura aberta em 2026-11-26. A fronteira é do plano em
//! `planejamento-1.0.0/wyd-net/`. A fatia F1 (2026-12-03) entrega transporte TCP async
//! com Tokio, sessão única por conta, revogação e validação do build 7662; o handshake
//! de fio continua bloqueado por `LPRT-03` e não é inventado. Os demais módulos seguem
//! como reservas do plano até a fatia dona ser aceita (`AGENTS.md` §5, item 1).

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod backpressure;
pub mod error;
pub mod observability;
pub mod protocol_bridge;
pub mod reconnect;
pub mod routing;
pub mod session;
pub mod transport;
pub mod validation;
