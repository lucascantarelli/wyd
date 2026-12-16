//! `wyd-core` — tick, entidades, cena, combate, IA, classes, skills e quests.
//!
//! As regras puras vivem em [`dominio`] e os tipos de valor em [`modelo`]; fórmula de
//! balanceamento é do `wyd-sim` e persistência é porta, não SQL. A fase `C2` extraiu
//! classe, linhagem, progressão, combate, habilidade, missão, cena e IA por assunto,
//! sem duplicar fórmula e sem porta ou adaptador no domínio. A fase `C3` moveu a
//! orquestração do tick para [`aplicacao`] e os sistemas para [`sistema`], mantendo
//! [`tick`] como fachada de compatibilidade. A fase `C4` adicionou a porta de relógio e
//! ligou eventos e relógio ao tick por injeção; a persistência de entidades fica em
//! checkpoint explícito no release da sessão (`LCORE-02`), e o contrato de
//! sessão/personagem da §3.2 de `wyd-core-0.1.0.md` (`CoreRepository`/`UnitOfWork`,
//! `LCORE-04`) vive em [`porta::core_repository`] e [`modelo::sessao`], sem SQL e
//! sem relógio real.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod adaptador;
pub mod ai;
pub mod aplicacao;
pub mod classes;
pub mod combat;
pub mod dominio;
pub mod entities;
pub mod modelo;
pub mod porta;
pub mod quests;
pub mod scene;
pub mod sistema;
pub mod skills;
pub mod tick;
