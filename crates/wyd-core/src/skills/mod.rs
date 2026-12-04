//! Aquisição de skill (`WYDCORE-F3`), com as rejeições documentadas.
//!
//! Regras: `deprecated/docs/wyd/skills.md` §1–§2. A skill pertence a uma classe e a uma
//! linhagem; a 9ª exige a 8ª da mesma linhagem; a 10ª exige 4.000 de fama; a 11ª exige
//! nível 281 e 1.000 de fama; a 12ª exige nível 321 e 12.000 de fama; o personagem tem
//! no máximo 24 skills. O custo em pontos e o requisito de nível vêm da entrada, porque
//! o catálogo de conteúdo é do `wyd-db` — nenhum número é inventado aqui.

use crate::classes::Classe;

/// Degrau da skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Degrau {
    /// Skill base (1ª a 8ª).
    Base,
    /// 9ª skill.
    Nona,
    /// 10ª skill.
    Decima,
    /// 11ª skill.
    DecimaPrimeira,
    /// 12ª skill.
    DecimaSegunda,
}

/// Ficha de uma skill vinda do catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Skill {
    /// Identificador estável.
    pub id: u32,
    /// Classe dona.
    pub classe: Classe,
    /// Linhagem (0..3).
    pub linhagem: u8,
    /// Degrau.
    pub degrau: Degrau,
    /// Ordem dentro da linhagem (1 a 8 nas base; 0 nos degraus de topo).
    pub ordem: u8,
    /// Custo em pontos de skill.
    pub custo: u32,
    /// Nível mínimo.
    pub nivel_minimo: u16,
    /// Fama mínima.
    pub fama_minima: u32,
    /// Skill anterior da mesma linhagem, quando exigida.
    pub prerequisito: Option<u32>,
}

/// Erro tipado de aquisição.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroSkill {
    /// Skill de outra classe.
    ClasseErrada,
    /// Skill repetida.
    JaAprendida,
    /// Pontos insuficientes.
    PontosInsuficientes,
    /// Pré-requisito ausente.
    Prerequisito,
    /// Fama insuficiente.
    FamaInsuficiente,
    /// Nível abaixo do mínimo.
    NivelBaixo,
    /// Limite de 24 skills.
    Limite,
}

/// Personagem no momento da compra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Personagem {
    /// Classe.
    pub classe: Classe,
    /// Nível.
    pub nivel: u16,
    /// Fama.
    pub fama: u32,
    /// Pontos de skill disponíveis.
    pub pontos: u32,
    /// IDs aprendidos.
    pub aprendidas: Vec<u32>,
    /// Linhagem da 8ª skill, quando houver.
    pub linhagem_da_oitava: Option<u8>,
}

impl Personagem {
    /// Personagem vazio da classe.
    #[must_use]
    pub fn novo(classe: Classe) -> Self {
        Self {
            classe,
            nivel: 1,
            fama: 0,
            pontos: 0,
            aprendidas: Vec::new(),
            linhagem_da_oitava: None,
        }
    }
}

/// Valida e aplica a aquisição.
pub fn aprender(personagem: &mut Personagem, skill: &Skill) -> Result<(), ErroSkill> {
    if skill.classe != personagem.classe {
        return Err(ErroSkill::ClasseErrada);
    }
    if personagem.aprendidas.contains(&skill.id) {
        return Err(ErroSkill::JaAprendida);
    }
    if personagem.aprendidas.len() >= 24 {
        return Err(ErroSkill::Limite);
    }
    if personagem.nivel < skill.nivel_minimo {
        return Err(ErroSkill::NivelBaixo);
    }
    if personagem.fama < skill.fama_minima {
        return Err(ErroSkill::FamaInsuficiente);
    }
    if personagem.pontos < skill.custo {
        return Err(ErroSkill::PontosInsuficientes);
    }
    if let Some(prerequisito) = skill.prerequisito {
        if !personagem.aprendidas.contains(&prerequisito) {
            return Err(ErroSkill::Prerequisito);
        }
    }
    if skill.degrau == Degrau::Nona {
        match personagem.linhagem_da_oitava {
            Some(linhagem) if linhagem == skill.linhagem => {}
            _ => return Err(ErroSkill::Prerequisito),
        }
    }
    personagem.pontos -= skill.custo;
    personagem.aprendidas.push(skill.id);
    if skill.degrau == Degrau::Base && skill.ordem == 8 {
        // A 8ª é a última Base da linhagem; a nona guarda a linhagem escolhida.
        personagem.linhagem_da_oitava.get_or_insert(skill.linhagem);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(id: u32, classe: Classe) -> Skill {
        Skill {
            id,
            classe,
            linhagem: 0,
            degrau: Degrau::Base,
            ordem: 1,
            custo: 3,
            nivel_minimo: 1,
            fama_minima: 0,
            prerequisito: None,
        }
    }

    #[test]
    fn classe_errada_e_recusada() {
        let mut p = Personagem::novo(Classe::Foema);
        assert_eq!(
            aprender(&mut p, &skill(1, Classe::TransKnight)),
            Err(ErroSkill::ClasseErrada)
        );
    }

    #[test]
    fn custo_e_limite_sao_respeitados() {
        let mut p = Personagem::novo(Classe::Foema);
        p.pontos = 2;
        assert_eq!(
            aprender(&mut p, &skill(1, Classe::Foema)),
            Err(ErroSkill::PontosInsuficientes)
        );
        p.pontos = 3;
        aprender(&mut p, &skill(1, Classe::Foema)).unwrap();
        assert_eq!(
            aprender(&mut p, &skill(1, Classe::Foema)),
            Err(ErroSkill::JaAprendida)
        );
    }

    #[test]
    fn nona_exige_oitava_da_mesma_linhagem() {
        let mut p = Personagem::novo(Classe::Huntress);
        p.pontos = 300;
        let nona = Skill {
            id: 9,
            classe: Classe::Huntress,
            linhagem: 0,
            degrau: Degrau::Nona,
            ordem: 0,
            custo: 255,
            nivel_minimo: 201,
            fama_minima: 0,
            prerequisito: Some(8),
        };
        p.nivel = 201;
        assert_eq!(aprender(&mut p, &nona), Err(ErroSkill::Prerequisito));
        p.aprendidas.push(8);
        p.linhagem_da_oitava = Some(1);
        assert_eq!(aprender(&mut p, &nona), Err(ErroSkill::Prerequisito));
        p.linhagem_da_oitava = Some(0);
        aprender(&mut p, &nona).unwrap();
    }

    #[test]
    fn fama_e_nivel_da_decima_segunda() {
        let mut p = Personagem::novo(Classe::BeastMaster);
        p.pontos = 10;
        let decima_segunda = Skill {
            id: 12,
            classe: Classe::BeastMaster,
            linhagem: 2,
            degrau: Degrau::DecimaSegunda,
            ordem: 0,
            custo: 1,
            nivel_minimo: 321,
            fama_minima: 12_000,
            prerequisito: None,
        };
        p.nivel = 320;
        assert_eq!(
            aprender(&mut p, &decima_segunda),
            Err(ErroSkill::NivelBaixo)
        );
        p.nivel = 321;
        assert_eq!(
            aprender(&mut p, &decima_segunda),
            Err(ErroSkill::FamaInsuficiente)
        );
        p.fama = 12_000;
        aprender(&mut p, &decima_segunda).unwrap();
    }
}
