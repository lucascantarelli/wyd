//! `wyd-server` — composição de canal, health, controle, captura (ECAP) e peer de A1.
//!
//! Estrutura inicial criada em 2026-11-26. A fronteira é do plano em
//! `planejamento-0.1.0/wyd-server/` e da spec do endpoint de captura. O binário principal sobe as
//! sondas de processo e o login CPSock da etapa 0 do `EPROD` (`_MSG_AccountLogin` → recusa
//! `0x011C` ou `_MSG_CNFAccountLogin`); mundo, personagem e sessão continuam fora. O `ECAP`
//! (`wyd-capture-endpoint`) e o peer local de captura (`wyd-peer-a1`, opção A de §9) existem como
//! harness de captura, não como servidor de jogo. Os demais módulos são reservas do plano e ganham
//! código com a página dona aceita (`AGENTS.md` §5, item 1).

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod auth;
pub mod capture;
pub mod channel;
pub mod composition;
pub mod config;
pub mod control;
pub mod delivery;
pub mod feature_flags;
pub mod health;
pub mod lifecycle;
pub mod login;
pub mod metrics;
pub mod observability;
pub mod peer;
pub mod status;
