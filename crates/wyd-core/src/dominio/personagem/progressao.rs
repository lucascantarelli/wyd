//! Progressão de HP e MP por classe (`C2`).

use super::classe::Classe;

impl Classe {
    /// HP máximo no nível: `base + (Con − base) × 2 + nível × hp/nível`.
    #[must_use]
    pub fn max_hp(self, level: u16, con: u32) -> u32 {
        let ficha = self.ficha();
        let nivel = u32::from(level.max(1));
        ficha
            .hp_base
            .saturating_add(con.saturating_sub(ficha.constituicao).saturating_mul(2))
            .saturating_add(nivel.saturating_mul(ficha.hp_por_nivel))
    }

    /// MP máximo no nível: `base + (Int − base) × 2 + nível × mp/nível`.
    #[must_use]
    pub fn max_mp(self, level: u16, int: u32) -> u32 {
        let ficha = self.ficha();
        let nivel = u32::from(level.max(1));
        ficha
            .mp_base
            .saturating_add(int.saturating_sub(ficha.inteligencia).saturating_mul(2))
            .saturating_add(nivel.saturating_mul(ficha.mp_por_nivel))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ficha_do_nivel_1_bate_com_a_tabela_publicada() {
        for (classe, hp, mp) in [
            (Classe::TransKnight, 83, 46),
            (Classe::Foema, 61, 68),
            (Classe::BeastMaster, 71, 57),
            (Classe::Huntress, 77, 61),
        ] {
            let ficha = classe.ficha();
            assert_eq!(classe.max_hp(1, ficha.constituicao), hp);
            assert_eq!(classe.max_mp(1, ficha.inteligencia), mp);
        }
    }

    #[test]
    fn constituicao_extra_aumenta_hp_em_dois() {
        let base = Classe::TransKnight.ficha();
        assert_eq!(
            Classe::TransKnight.max_hp(10, base.constituicao + 5),
            Classe::TransKnight.max_hp(10, base.constituicao) + 10
        );
    }
}
