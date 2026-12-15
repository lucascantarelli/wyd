//! `wyd-core` — tick, entidades, cena, combate, IA, classes, skills e quests.
//!
//! As regras puras vivem aqui; fórmula de balanceamento é do `wyd-sim` e persistência é
//! porta, não SQL. A F1 entregou tick/ECS, a F2 o combate, e a F3 fecha o catálogo de
//! classes e os modelos de IA, skill e quest. Nenhum número de conteúdo é inventado:
//! a fonte de cada tabela está no módulo dono.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod adaptador;
pub mod ai;
pub mod classes;
pub mod combat;
pub mod entities;
pub mod porta;
pub mod quests;
pub mod scene;
pub mod skills;
pub mod tick;
