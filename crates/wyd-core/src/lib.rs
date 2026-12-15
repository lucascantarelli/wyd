//! `wyd-core` — tick, entidades, cena, combate, IA, classes, skills e quests.
//!
//! As regras puras vivem em [`dominio`] e os tipos de valor em [`modelo`]; fórmula de
//! balanceamento é do `wyd-sim` e persistência é porta, não SQL. A fase `C2` extraiu
//! classe, linhagem, progressão, combate, habilidade, missão, cena e IA por assunto,
//! sem duplicar fórmula e sem porta ou adaptador no domínio.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod adaptador;
pub mod ai;
pub mod classes;
pub mod combat;
pub mod dominio;
pub mod entities;
pub mod modelo;
pub mod porta;
pub mod quests;
pub mod scene;
pub mod skills;
pub mod tick;
