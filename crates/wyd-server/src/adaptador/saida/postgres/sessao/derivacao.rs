//! Deriva e sincroniza `skill_bonus` na leitura dos resumos pelo adaptador PostgreSQL.
//!
//! O cálculo fica no domínio; aqui se lê o custo das skills aprendidas em
//! `game.character_skill`/`content.skill_catalog`, aplica-se ao resumo lido e
//! grava-se o derivado em `game.character` quando diverge do persistido. Assim o
//! CAS de `ApplyBonus`/level-up vê o mesmo valor no resumo e no banco.

use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::porta::core_repository::StoreError;
use wyd_db::adaptador::postgres::core_repository::{AdaptadorCore, PersonagemNovo};

use super::SessaoPostgres;
use crate::dominio::skill_bonus::derivar_skill_bonus;

pub(super) fn listar(
    sessao: &SessaoPostgres,
    conta: AccountId,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    sessao.em_contexto(|| {
        let core = sessao.core();
        let lista = core.listar_personagens(conta)?;
        derivar_lista(&core, lista)
    })
}

pub(super) fn criar(
    sessao: &SessaoPostgres,
    conta: AccountId,
    banco: &PersonagemNovo,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    sessao.em_contexto(|| {
        let core = sessao.core();
        let lista = core.criar_personagem(conta, banco)?;
        derivar_lista(&core, lista)
    })
}

pub(super) fn excluir(
    sessao: &SessaoPostgres,
    conta: AccountId,
    slot: i16,
    nome: &str,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    sessao.em_contexto(|| {
        let core = sessao.core();
        let lista = core.excluir_personagem(conta, slot, nome)?;
        derivar_lista(&core, lista)
    })
}

fn derivar_lista(
    core: &AdaptadorCore,
    mut lista: Vec<PersonagemResumo>,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    for resumo in &mut lista {
        let Some(custo) = core.custo_de_skills_aprendidas(resumo.character_id)? else {
            continue;
        };
        let Some(valor) = derivar_skill_bonus(resumo, custo, false) else {
            continue;
        };
        if valor != resumo.skill_bonus {
            core.sincronizar_skill_bonus(resumo.character_id, resumo.skill_bonus, valor)?;
            resumo.skill_bonus = valor;
        }
    }
    Ok(lista)
}
