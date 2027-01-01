//! Regras puras de `_MSG_ApplyBonus` (`0x0277`): tipos 0 (atributos) e 1
//! (especiais). O tipo 2 (aprender skill) é roteado antes de `decidir` pelo
//! handler da Fase 5 (`selecao/bonus_skill.rs`); `decidir` mantém o tipo 2 como
//! `Ignorar("tipo_fora_do_escopo")` para chamadas diretas.
//!
//! Fonte: `Source/Code/TMSrv/_MSG_ApplyBonus.cpp` (commit `08584c4f`) e plano
//! `planejamento-0.1.0/wyd-server/docs/planos/fase-3-apply-bonus.md`.
//!
//! Limites conhecidos (`H`):
//! - Aviso de recusa usa `g_pMessageStringTable` do legado; o texto não está
//!   no repositório, então o servidor só registra o motivo no log.
//! - Celestial/Subcelestial (`max_special_level += 3*400`) fica para a frente
//!   do modelo de tier (`ClassMaster`).

use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::personagem::PersonagemResumo;

use super::score;

/// Decisão do domínio para um pacote `ApplyBonus`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisaoDeBonus {
    /// Alocação válida: persistir e aplicar o resumo final.
    Aplicar(Box<PlanoDeBonus>),
    /// Tipo 0 sem pontos livres: só reenviar o score (`SendScore`).
    SomenteScore,
    /// Tipo 1 sem pontos livres: só reenviar `UpdateEtc` (`SendEtc`).
    SomenteEtc,
    /// Recusa de regra (aviso legado `H`): sem mudança e só log.
    Recusar(&'static str),
    /// Entrada inválida/fora da faixa: sem mudança e só log.
    Ignorar(&'static str),
}

/// Alteração persistida e resumo final do personagem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanoDeBonus {
    /// Resumo do personagem depois da alocação.
    pub depois: PersonagemResumo,
    /// Campos a gravar na transação do `ApplyBonus`.
    pub alteracao: AlteracaoDeBonus,
}

/// Aplica a regra do `BonusType` sobre o resumo atual.
#[must_use]
pub fn decidir(personagem: &PersonagemResumo, bonus_type: i16, detail: i16) -> DecisaoDeBonus {
    if personagem.hp <= 0 {
        return DecisaoDeBonus::Recusar("morto");
    }
    match bonus_type {
        0 => decidir_score(personagem, detail),
        1 => decidir_especial(personagem, detail),
        2 => DecisaoDeBonus::Ignorar("tipo_fora_do_escopo"),
        _ => DecisaoDeBonus::Ignorar("tipo_desconhecido"),
    }
}

fn decidir_score(personagem: &PersonagemResumo, detail: i16) -> DecisaoDeBonus {
    if personagem.score_bonus <= 0 {
        return DecisaoDeBonus::SomenteScore;
    }
    if !(0..=3).contains(&detail) {
        return DecisaoDeBonus::Ignorar("atributo_fora_da_faixa");
    }
    let pontos: i32 = if personagem.score_bonus >= 300 {
        100
    } else {
        1
    };
    let passo = i16::try_from(pontos).unwrap_or(i16::MAX);
    let indice = usize::try_from(detail).unwrap_or(0);
    let atuais = [
        personagem.base_score.strength,
        personagem.base_score.intelligence,
        personagem.base_score.dexterity,
        personagem.base_score.constitution,
    ];
    let Some(novo) = atuais[indice].checked_add(passo) else {
        return DecisaoDeBonus::Recusar("atributo_no_limite");
    };
    let mut depois = personagem.clone();
    depois.score_bonus -= pontos;
    match indice {
        0 => depois.base_score.strength = novo,
        1 => {
            depois.base_score.intelligence = novo;
            depois.base_score.max_mp = depois.base_score.max_mp.saturating_add(2 * pontos);
        }
        2 => depois.base_score.dexterity = novo,
        _ => {
            depois.base_score.constitution = novo;
            depois.base_score.max_hp = depois.base_score.max_hp.saturating_add(2 * pontos);
        }
    }
    depois.current_score = score::recalcular(&depois);
    let vida_max = if indice == 1 || indice == 3 {
        depois.hp_max = depois.current_score.max_hp;
        depois.mp_max = depois.current_score.max_mp;
        Some([depois.hp_max, depois.mp_max])
    } else {
        None
    };
    let atributos = [
        depois.base_score.strength,
        depois.base_score.intelligence,
        depois.base_score.dexterity,
        depois.base_score.constitution,
    ];
    DecisaoDeBonus::Aplicar(Box::new(PlanoDeBonus {
        alteracao: alteracao_entre(personagem, &depois, Some(atributos), None, vida_max),
        depois,
    }))
}

fn decidir_especial(personagem: &PersonagemResumo, detail: i16) -> DecisaoDeBonus {
    if personagem.special_bonus <= 0 {
        return DecisaoDeBonus::SomenteEtc;
    }
    if !(0..=3).contains(&detail) {
        return DecisaoDeBonus::Ignorar("especial_fora_da_faixa");
    }
    let indice = usize::try_from(detail).unwrap_or(0);
    // `BaseScore.Level` é 0-based na referência; o banco guarda 1-based.
    let maximo_nivel = 3 * personagem.level;
    let maximo = if (indice == 1 && personagem.learned_skill_mask & (1 << 7) != 0)
        || (indice == 2 && personagem.learned_skill_mask & (1 << 15) != 0)
        || (indice == 3 && personagem.learned_skill_mask & (1 << 23) != 0)
    {
        255
    } else {
        200
    };
    let atual = i32::from(personagem.special[indice]);
    if atual >= (maximo_nivel >> 1) || atual >= maximo {
        return DecisaoDeBonus::Recusar("especial_no_limite");
    }
    let mut depois = personagem.clone();
    depois.special_bonus -= 1;
    let novo = i16::try_from(atual + 1).unwrap_or(i16::MAX);
    depois.special[indice] = novo;
    depois.base_score.special[indice] = novo;
    depois.current_score = score::recalcular(&depois);
    let especial = [
        i32::from(depois.special[0]),
        i32::from(depois.special[1]),
        i32::from(depois.special[2]),
        i32::from(depois.special[3]),
    ];
    DecisaoDeBonus::Aplicar(Box::new(PlanoDeBonus {
        alteracao: alteracao_entre(personagem, &depois, None, Some(especial), None),
        depois,
    }))
}

fn alteracao_entre(
    antes: &PersonagemResumo,
    depois: &PersonagemResumo,
    atributos: Option<[i16; 4]>,
    especial: Option<[i32; 4]>,
    vida_max: Option<[i32; 2]>,
) -> AlteracaoDeBonus {
    AlteracaoDeBonus {
        score_bonus_expected: antes.score_bonus,
        score_bonus_after: depois.score_bonus,
        special_bonus_expected: antes.special_bonus,
        special_bonus_after: depois.special_bonus,
        atributos,
        especial,
        vida_max,
    }
}

#[cfg(test)]
mod testes;
