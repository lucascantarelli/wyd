//! Textos do Campo de Treinamento (`assets/npc/quest_dialogo.tsv`).
//!
//! `H` até a captura 7662: os textos vêm de `newbieSteps` do OpenWYD
//! (`_MSG_Quest.cpp:1895-2100`); todos cabem em CP1252 e em 128 bytes
//! (`MessagePanel`/`MessageChat`).

use std::sync::OnceLock;

use super::super::dialogo;
use super::super::npc::ErroNpc;
use super::Estagio;

const TEXTOS_TSV: &str = include_str!("../../../assets/npc/quest_dialogo.tsv");
const CHAVES: [&str; 16] = [
    "etapa1_ja",
    "etapa1_sem_chave",
    "etapa1_completa",
    "etapa1_recompensa",
    "etapa2_ja",
    "etapa2_sem_chave",
    "etapa2_completa",
    "etapa2_recompensa",
    "etapa3_ja",
    "etapa3_sem_chave",
    "etapa3_completa",
    "etapa3_recompensa",
    "etapa4_ja",
    "etapa4_sem_chave",
    "etapa4_completa",
    "etapa4_recompensa",
];

type Textos = [&'static str; 16];

fn carregar() -> Result<Textos, String> {
    dialogo::carregar(TEXTOS_TSV, &CHAVES)
}

fn textos() -> Result<&'static Textos, ErroNpc> {
    static TEXTOS: OnceLock<Result<Textos, String>> = OnceLock::new();
    dialogo::obter(&TEXTOS, carregar)
}

/// Valida o asset de diálogo da quest no preparo (fail-closed no boot).
pub(super) fn validar() -> Result<(), ErroNpc> {
    textos().map(|_| ())
}

fn base(estagio: Estagio) -> usize {
    (usize::from(estagio.numero()) - 1) * 4
}

pub(super) fn ja(estagio: Estagio) -> Result<&'static str, ErroNpc> {
    Ok(textos()?[base(estagio)])
}

pub(super) fn sem_chave(estagio: Estagio) -> Result<&'static str, ErroNpc> {
    Ok(textos()?[base(estagio) + 1])
}

pub(super) fn completa(estagio: Estagio) -> Result<&'static str, ErroNpc> {
    Ok(textos()?[base(estagio) + 2])
}

pub(super) fn recompensa(estagio: Estagio) -> Result<&'static str, ErroNpc> {
    Ok(textos()?[base(estagio) + 3])
}
