//! `wyd-bots` — QA de processo, carga concorrente, convivência sintética e cenários de jogo.
//!
//! O bot mede o que o `wyd-server` publica hoje (`/health`, `/ready` e o CPSock de
//! login, seleção e `Action`) e não inventa contrato de família ainda ausente. O
//! relatório é estável, sem payload, sem PII e sem credencial. A fase `B2` extraiu
//! cenário, passo, expectativa e veredito para [`modelo`] e [`dominio`] puros, sem
//! rede; a `B3` criou as portas de cliente, relógio e saída, moveu a execução para
//! [`aplicacao`] e a configuração/CLI para [`bootstrap`]; a `B4` trouxe o cliente
//! CPSock de login e a `B5` os cenários de login e movimento.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod adaptador;
pub mod aplicacao;
pub mod bootstrap;
pub mod dominio;
pub mod modelo;
pub mod porta;
pub mod reporting;
