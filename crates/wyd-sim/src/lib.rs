//! `wyd-sim` — fórmulas puras: dano, acerto, progressão, regeneração e cenário.
//!
//! A fonte de cada número é declarada no módulo dono. O build 7662 não publica a curva de
//! EXP; por isso [`xp::ExpTable`] recebe a tabela do conteúdo em vez de inventar uma.
//! Nenhuma fórmula usa relógio, I/O ou `f64`; o mesmo seed produz o mesmo relatório.
//! A fase `S2` extraiu [`modelo`] e moveu as fórmulas para [`dominio`]; o cenário chama
//! a composição em [`aplicacao`], sem recalcular regra. A fase `S4` separou o cenário em
//! [`cenario`] (`entrada`, `execucao` e `relatorio`), mantendo [`scenario`] como compatibilidade.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod accuracy;
pub mod aplicacao;
pub mod arithmetic;
pub mod cenario;
pub mod damage;
pub mod dominio;
pub mod drop;
pub mod economy;
pub mod hash;
pub mod modelo;
pub mod movement;
pub mod regen;
pub mod scenario;
pub mod version;
pub mod xp;
