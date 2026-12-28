//! Catálogo puro de skills de golpe (`content.skill_catalog`).
//!
//! O servidor carrega as linhas habilitadas uma vez no boot e consulta pelo
//! `SkillIndex` do pacote `Attack`; skill ausente ou inválida recusa o ataque.
//! A validação é fail-closed, como o catálogo de loja (`G-08`).

use std::collections::BTreeMap;

use wyd_sim::dominio::combate::HabilidadeDeGolpe;

/// Recusa de montagem do catálogo de habilidades.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroHabilidade {
    /// Índice fora de `0..=247` (`ck_skill_catalog_indice`).
    IndiceInvalido(u16),
    /// O mesmo índice apareceu duas vezes.
    Duplicada(u16),
}

/// Habilidades habilitadas indexadas por `skill_index`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogoDeHabilidades {
    habilidades: BTreeMap<u16, HabilidadeDeGolpe>,
}

impl CatalogoDeHabilidades {
    /// Valida e monta o catálogo; índice fora de `0..=247` ou duplicado é
    /// recusado no boot.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroHabilidade::IndiceInvalido`] para índice fora da faixa e
    /// [`ErroHabilidade::Duplicada`] quando o índice se repete.
    pub fn de_habilidades(linhas: &[HabilidadeDeGolpe]) -> Result<Self, ErroHabilidade> {
        let mut habilidades = BTreeMap::new();
        for linha in linhas {
            if linha.indice > 247 {
                return Err(ErroHabilidade::IndiceInvalido(linha.indice));
            }
            if habilidades.insert(linha.indice, *linha).is_some() {
                return Err(ErroHabilidade::Duplicada(linha.indice));
            }
        }
        Ok(Self { habilidades })
    }

    /// Habilidade pelo `skill_index` do fio; índice negativo ou ausente é `None`.
    #[must_use]
    pub fn obter(&self, indice: i16) -> Option<HabilidadeDeGolpe> {
        u16::try_from(indice)
            .ok()
            .and_then(|indice| self.habilidades.get(&indice).copied())
    }

    /// Quantidade de habilidades carregadas.
    #[must_use]
    pub fn total(&self) -> usize {
        self.habilidades.len()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linha(indice: u16) -> HabilidadeDeGolpe {
        HabilidadeDeGolpe {
            indice,
            mana_spent: 1,
            instance_type: 1,
            instance_value: 1,
            affect_value: 0,
            passive: false,
            max_target: 1,
            range_tiles: 1,
            aggressive: true,
            target_type: 1,
            party: false,
        }
    }

    #[test]
    fn catalogo_aceita_e_consulta_por_indice_do_fio() {
        let catalogo =
            CatalogoDeHabilidades::de_habilidades(&[linha(0), linha(79)]).expect("válido");
        assert_eq!(catalogo.total(), 2);
        assert_eq!(catalogo.obter(79).map(|hab| hab.indice), Some(79));
        assert_eq!(catalogo.obter(78), None);
        assert_eq!(catalogo.obter(-1), None);
    }

    #[test]
    fn catalogo_recusa_indice_fora_e_duplicado() {
        assert_eq!(
            CatalogoDeHabilidades::de_habilidades(&[linha(248)]),
            Err(ErroHabilidade::IndiceInvalido(248))
        );
        assert_eq!(
            CatalogoDeHabilidades::de_habilidades(&[linha(7), linha(7)]),
            Err(ErroHabilidade::Duplicada(7))
        );
    }
}
