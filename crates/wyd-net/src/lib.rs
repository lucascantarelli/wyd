//! `wyd-net` — transporte TCP async, sessão única, limites, framing local e métricas.
//!
//! A fatia F1 (2026-12-03) entregou o transporte Tokio, a sessão única e a revogação.
//! F2 adiciona limite por IP/sessão, backpressure e descarte de quadro malformado; F3
//! publica métricas; F4 fecha a suíte. A fase `N2` extraiu modelo e domínio puros:
//! sessão, taxa, pressão e limites não importam Tokio. A fase `N3` adicionou portas
//! (transporte, relógio, métricas) e casos de uso (`aplicacao`) com o perfil medido em
//! `LNET-01` (2026-12-17); a `N4` colocou TCP, tarefas e timeouts em `adaptador::tokio`
//! e a `N5` fechou a guarda de importação e de 300 linhas. O handshake real continua
//! bloqueado por `LPRT-03`/`LPRT-06` e **não** é inventado: o enquadramento daqui é
//! harness local.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod adaptador;
pub mod aplicacao;
pub mod backpressure;
pub mod dominio;
pub mod error;
pub mod modelo;
pub mod observability;
pub mod porta;
pub mod probe;
pub mod protocol_bridge;
pub mod rate_limit;
pub mod session;
pub mod transport;
pub mod validacao;
pub mod validation;
