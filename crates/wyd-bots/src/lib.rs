//! `wyd-bots` — QA de processo, carga concorrente e convivência sintética.
//!
//! O fio de jogo (login/entrada em cena) continua bloqueado por `LPRT-03` e pelo EPROD;
//! esta fatia mede o que o `wyd-server` publica hoje (`/health`, `/ready`) e não inventa
//! handshake. O relatório é estável, sem payload e sem PII. A fase `B2` extraiu cenário,
//! passo, expectativa e veredito para [`modelo`] e [`dominio`] puros, sem rede; a `B3`
//! criou as portas de cliente, relógio e saída, moveu a execução para [`aplicacao`] e a
//! configuração/CLI para [`bootstrap`].

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod adaptador;
pub mod aplicacao;
pub mod bootstrap;
pub mod dominio;
pub mod modelo;
pub mod porta;
pub mod reporting;
