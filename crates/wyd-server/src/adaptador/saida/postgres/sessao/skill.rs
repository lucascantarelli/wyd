//! Caso de uso do `_MSG_ApplyBonus` tipo 2 ligado ao [super::postgres::SessaoPostgres].

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::skill::AlteracaoDeSkill;
use wyd_core::porta::core_repository::StoreError;

use super::SessaoPostgres;
use crate::dominio::skill_master::DadosDeSkillMaster;

pub(super) fn dados(
    banco: &SessaoPostgres,
    detalhe: i16,
) -> Result<Option<DadosDeSkillMaster>, StoreError> {
    let lido = banco.em_contexto(|| banco.core().dados_de_skill_master(detalhe))?;
    Ok(lido.map(|linha| DadosDeSkillMaster {
        skill_index: linha.skill_index,
        skill_point: i32::from(linha.skill_point),
        req_level: i32::from(linha.req_level),
        req_str: i32::from(linha.req_str),
        req_int: i32::from(linha.req_int),
        req_dex: i32::from(linha.req_dex),
        req_con: i32::from(linha.req_con),
    }))
}

pub(super) fn aplicar(
    banco: &SessaoPostgres,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    alteracao: AlteracaoDeSkill,
) -> Result<(), StoreError> {
    banco.em_contexto(|| {
        banco
            .core()
            .aplicar_skill(sessao, conta, personagem, &alteracao)
    })
}
