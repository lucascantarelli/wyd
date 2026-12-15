//! `wyd-bots` — QA de processo, carga concorrente e convivência sintética.
//!
//! O fio de jogo (login/entrada em cena) continua bloqueado por `LPRT-03` e pelo EPROD;
//! esta fatia mede o que o `wyd-server` publica hoje (`/health`, `/ready`) e não inventa
//! handshake. O relatório é estável, sem payload e sem PII. A fase `B2` extraiu cenário,
//! passo, expectativa e veredito para [`modelo`] e [`dominio`] puros, sem rede.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod adaptador;
pub mod coexistence_bot;
pub mod config;
pub mod dominio;
pub mod load_bot;
pub mod modelo;
pub mod porta;
pub mod qa_bot;
pub mod reporting;
pub mod scenario_runner;
