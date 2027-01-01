//! Regras puras do `ApplyBonus` tipo 2 (Skillmaster) e do gate SOUL.
//!
//! Fonte: `_MSG_ApplyBonus.cpp` (tipo 2, commit `08584c4f`) e decisão do dono
//! (2026-12-31): requisitos lidos de `content.item_catalog` 5000..5095 e
//! `content.skill_catalog`, fail-closed; sem migration. Recusas são tipadas e
//! não mutam o personagem; os textos de `SendClientMessage` vêm do `Language.txt`
//! legado (blob `70668d5d`) e cabem em `MessagePanel` (CP1252, 128 B).

use wyd_core::modelo::personagem::{PersonagemResumo, Tier};
use wyd_core::modelo::skill::AlteracaoDeSkill;

use super::score;

/// Primeiro `Detail` de skill de classe (`5000`).
pub const DETAIL_MIN: i16 = 5000;
/// Último `Detail` de skill de classe (`5095`).
pub const DETAIL_MAX: i16 = 5095;
/// Índice de `Limite_da_Alma` (SOUL).
pub const SOUL_INDEX: i16 = 102;
/// Bits das 8ª/16ª/24ª skills (`skillpos` 7, 15 e 23).
pub const BITS_ESPECIAIS: i64 = (1 << 7) | (1 << 15) | (1 << 23);
/// Ouro cobrado pela 8ª/16ª/24ª skill.
pub const CUSTO_ESPECIAL: i64 = 50_000_000;
/// Maestria inicial da linha em `game.character_skill`.
pub const MAESTRIA_APRENDIDA: i16 = 300;

/// Dados de `content.item_catalog`/`content.skill_catalog` para um `Detail`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DadosDeSkillMaster {
    /// Índice em `content.skill_catalog` (`Detail - 5000`).
    pub skill_index: i16,
    /// Custo em pontos de skill (`content.skill_catalog.skill_point`).
    pub skill_point: i32,
    /// Nível mínimo (`content.item_catalog.req_level`).
    pub req_level: i32,
    /// Requisito de força do item (lido e validado; não aplicado pela referência).
    pub req_str: i32,
    /// Requisito de inteligência, comparado com `Special[1]`.
    pub req_int: i32,
    /// Requisito de destreza, comparado com `Special[2]`.
    pub req_dex: i32,
    /// Requisito de constituição, comparado com `Special[3]`.
    pub req_con: i32,
}

/// Motivo tipado de recusa de aprendizado de skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecusaSkill {
    /// `Detail` fora de `5000..=5095` (`5102` incluído; SOUL só pelo gate).
    DetalheForaDaFaixa,
    /// Linha ausente ou desabilitada em `item_catalog`/`skill_catalog`.
    DadoAusente,
    /// Linha com índice, custo ou requisito inválido.
    DadoInvalido,
    /// Classe do personagem diferente de `skillclass`.
    ClasseDiferente,
    /// O bit da skill já está em `learned_skill_mask`.
    JaAprendida,
    /// `skill_point` maior que `skill_bonus`.
    PontoDeSkillInsuficiente,
    /// 8ª/16ª/24ª skill sem os 7 bits anteriores do bloco.
    SlotEspecialExigeAnteriores,
    /// Já existe um bit entre 7/15/23 ligado.
    SlotEspecialJaUsado,
    /// Ouro insuficiente para a 8ª/16ª/24ª skill.
    OuroInsuficiente,
    /// Nível abaixo de `req_level`.
    NivelInsuficiente,
    /// `Special[1]` abaixo de `req_int`.
    InteligenciaInsuficiente,
    /// `Special[2]` abaixo de `req_dex`.
    DestrezaInsuficiente,
    /// `Special[3]` abaixo de `req_con`.
    ConstituicaoInsuficiente,
    /// `Limite_da_Alma` (102) fora do Mortal.
    SoulSomenteMortal,
}

impl RecusaSkill {
    /// Texto estável para o log de recusa.
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::DetalheForaDaFaixa => "detail_fora_da_faixa",
            Self::DadoAusente => "dado_de_skill_ausente",
            Self::DadoInvalido => "dado_de_skill_invalido",
            Self::ClasseDiferente => "classe_diferente",
            Self::JaAprendida => "ja_aprendida",
            Self::PontoDeSkillInsuficiente => "ponto_de_skill_insuficiente",
            Self::SlotEspecialExigeAnteriores => "slot_especial_exige_anteriores",
            Self::SlotEspecialJaUsado => "slot_especial_ja_usado",
            Self::OuroInsuficiente => "ouro_insuficiente",
            Self::NivelInsuficiente => "nivel_insuficiente",
            Self::InteligenciaInsuficiente => "inteligencia_insuficiente",
            Self::DestrezaInsuficiente => "destreza_insuficiente",
            Self::ConstituicaoInsuficiente => "constituicao_insuficiente",
            Self::SoulSomenteMortal => "soul_somente_mortal",
        }
    }

    /// Texto legado de `SendClientMessage` (`Language.txt`, blob `70668d5d`).
    ///
    /// Devolve `None` para recusas sem mensagem no cliente (fora da faixa,
    /// dado ausente/inválido e gate SOUL, que não existiam no legado).
    #[must_use]
    pub fn mensagem_cliente(self) -> Option<String> {
        let texto = match self {
            Self::DetalheForaDaFaixa
            | Self::DadoAusente
            | Self::DadoInvalido
            | Self::SoulSomenteMortal => {
                return None;
            }
            Self::ClasseDiferente => "Não pode aprender habilidades de outra classe.",
            Self::JaAprendida => "Você já aprendeu essa habilidade.",
            Self::PontoDeSkillInsuficiente => "Não possui pontos suficientes.",
            Self::SlotEspecialExigeAnteriores => {
                "É necessário aprendar todas as skills antes da 8ª Skill."
            }
            Self::SlotEspecialJaUsado => "8ª Skill pode ser somente da 1ª Classe.",
            Self::OuroInsuficiente => {
                return Some(format!("Você precisa de {CUSTO_ESPECIAL} Gold."));
            }
            Self::NivelInsuficiente => "Não possui nível para aprender essa habilidade.",
            Self::InteligenciaInsuficiente
            | Self::DestrezaInsuficiente
            | Self::ConstituicaoInsuficiente => {
                "Não possui aprendizado para obter essa habilidade."
            }
        };
        Some(texto.to_string())
    }
}

/// Resultado do aprendizado: resumo final e campos da transação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanoDeSkill {
    /// Resumo do personagem depois do aprendizado.
    pub depois: PersonagemResumo,
    /// Campos a gravar na transação do `ApplyBonus` tipo 2.
    pub alteracao: AlteracaoDeSkill,
}

/// Gate reutilizável da SOUL: `Limite_da_Alma` (102) só passa em Mortal.
///
/// # Errors
///
/// Devolve [`RecusaSkill::SoulSomenteMortal`] para `skill_index` 102 fora do Mortal.
pub fn gate_soul(personagem: &PersonagemResumo, skill_index: i16) -> Result<(), RecusaSkill> {
    if skill_index == SOUL_INDEX && personagem.tier != Tier::Mortal {
        return Err(RecusaSkill::SoulSomenteMortal);
    }
    Ok(())
}

/// Valida o aprendizado de skill pelo `Detail` do Skillmaster sem mutar o resumo.
///
/// # Errors
///
/// Devolve [`RecusaSkill`] tipada; dado ausente/inválido é fail-closed.
pub fn pode_aprender(
    personagem: &PersonagemResumo,
    detail: i16,
    dados: Option<&DadosDeSkillMaster>,
) -> Result<(), RecusaSkill> {
    if detail < DETAIL_MIN {
        return Err(RecusaSkill::DetalheForaDaFaixa);
    }
    let skill_index = detail - DETAIL_MIN;
    gate_soul(personagem, skill_index)?;
    if detail > DETAIL_MAX {
        return Err(RecusaSkill::DetalheForaDaFaixa);
    }
    let Some(dados) = dados else {
        return Err(RecusaSkill::DadoAusente);
    };
    validar_dados(skill_index, dados)?;
    let skillclass = skill_index / 24;
    let skillpos = skill_index % 24;
    if personagem.class != skillclass {
        return Err(RecusaSkill::ClasseDiferente);
    }
    let bit = 1i64 << skillpos;
    if personagem.learned_skill_mask & bit != 0 {
        return Err(RecusaSkill::JaAprendida);
    }
    if i64::from(dados.skill_point) > i64::from(personagem.skill_bonus) {
        return Err(RecusaSkill::PontoDeSkillInsuficiente);
    }
    if matches!(skillpos, 7 | 15 | 23) {
        let anteriores = ((1i64 << 7) - 1) << (skillpos - 7);
        if personagem.learned_skill_mask & anteriores != anteriores {
            return Err(RecusaSkill::SlotEspecialExigeAnteriores);
        }
        if personagem.learned_skill_mask & BITS_ESPECIAIS != 0 {
            return Err(RecusaSkill::SlotEspecialJaUsado);
        }
        if personagem.coin < CUSTO_ESPECIAL {
            return Err(RecusaSkill::OuroInsuficiente);
        }
    }
    if personagem.level < dados.req_level {
        return Err(RecusaSkill::NivelInsuficiente);
    }
    if i32::from(personagem.special[1]) < dados.req_int {
        return Err(RecusaSkill::InteligenciaInsuficiente);
    }
    if i32::from(personagem.special[2]) < dados.req_dex {
        return Err(RecusaSkill::DestrezaInsuficiente);
    }
    if i32::from(personagem.special[3]) < dados.req_con {
        return Err(RecusaSkill::ConstituicaoInsuficiente);
    }
    Ok(())
}

fn validar_dados(skill_index: i16, dados: &DadosDeSkillMaster) -> Result<(), RecusaSkill> {
    let valido = dados.skill_index == skill_index
        && (0..=247).contains(&dados.skill_index)
        && dados.skill_point >= 0
        && (0..=400).contains(&dados.req_level)
        && dados.req_str >= 0
        && dados.req_int >= 0
        && dados.req_dex >= 0
        && dados.req_con >= 0;
    if valido {
        Ok(())
    } else {
        Err(RecusaSkill::DadoInvalido)
    }
}

/// Valida e aplica o aprendizado, devolvendo o resumo e a alteração persistida.
///
/// A validação é feita uma única vez por [`pode_aprender`], inclusive quando
/// `dados` é `None` (`Detail` fora da faixa ou ausente).
///
/// # Errors
///
/// Devolve [`RecusaSkill`] quando [`pode_aprender`] recusa; o resumo não muda.
pub fn aplicar_aprendizado(
    personagem: &PersonagemResumo,
    detail: i16,
    dados: Option<&DadosDeSkillMaster>,
) -> Result<PlanoDeSkill, RecusaSkill> {
    pode_aprender(personagem, detail, dados)?;
    let dados = dados.ok_or(RecusaSkill::DadoAusente)?;
    let skill_index = detail - DETAIL_MIN;
    let skillpos = skill_index % 24;
    let bit = 1i64 << skillpos;
    let custo = if matches!(skillpos, 7 | 15 | 23) {
        CUSTO_ESPECIAL
    } else {
        0
    };
    let mut depois = personagem.clone();
    depois.learned_skill_mask |= bit;
    depois.skill_bonus -= dados.skill_point;
    depois.coin = depois
        .coin
        .checked_sub(custo)
        .ok_or(RecusaSkill::OuroInsuficiente)?;
    depois.current_score = score::recalcular(&depois);
    let alteracao = AlteracaoDeSkill {
        learned_skill_mask_expected: personagem.learned_skill_mask,
        learned_skill_mask_after: depois.learned_skill_mask,
        skill_bonus_expected: personagem.skill_bonus,
        skill_bonus_after: depois.skill_bonus,
        coin_expected: personagem.coin,
        coin_after: depois.coin,
        skill_index,
        mastery: MAESTRIA_APRENDIDA,
        current_score: depois.current_score,
    };
    Ok(PlanoDeSkill { depois, alteracao })
}

#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_textos;
