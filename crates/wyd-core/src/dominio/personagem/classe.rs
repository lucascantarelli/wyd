//! Catálogo fechado das quatro classes e ficha inicial (`WYDCORE-F3`, `C2`).
//!
//! Fonte: `deprecated/docs/wyd/classes.md` §1.1, derivado de `Basedef.cpp` e do
//! `BaseMob` do cliente 7662. O catálogo tem exatamente as quatro classes do jogo;
//! não existe variante placeholder, e `ClassMaster`/Arch ficam fora desta fatia.

/// Classe jogável.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Classe {
    /// TransKnight: guardião, espada/machado/escudo.
    TransKnight,
    /// Foema: maga elemental, cajado.
    Foema,
    /// BeastMaster: invocador híbrido.
    BeastMaster,
    /// Huntress: dano à distância, arco/garra.
    Huntress,
}

/// Estilo de combate predominante, derivado da arma e do atributo principal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estilo {
    /// Corpo a corpo.
    CorpoACorpo,
    /// Magia.
    Magia,
    /// Híbrido corpo a corpo/invocação.
    Hibrido,
    /// À distância.
    Distancia,
}

/// Ficha inicial publicada para o nível 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ficha {
    /// Força base.
    pub forca: u32,
    /// Inteligência base.
    pub inteligencia: u32,
    /// Destreza base.
    pub destreza: u32,
    /// Constituição base.
    pub constituicao: u32,
    /// HP base.
    pub hp_base: u32,
    /// MP base.
    pub mp_base: u32,
    /// HP ganho por nível.
    pub hp_por_nivel: u32,
    /// MP ganho por nível.
    pub mp_por_nivel: u32,
}

impl Classe {
    /// As quatro classes, na ordem do cliente (`TK`, `FM`, `BM`, `HT`).
    pub const TODAS: [Self; 4] = [
        Self::TransKnight,
        Self::Foema,
        Self::BeastMaster,
        Self::Huntress,
    ];

    /// Nome legado.
    #[must_use]
    pub const fn nome(self) -> &'static str {
        match self {
            Self::TransKnight => "TransKnight",
            Self::Foema => "Foema",
            Self::BeastMaster => "BeastMaster",
            Self::Huntress => "Huntress",
        }
    }

    /// Ficha inicial documentada.
    #[must_use]
    pub const fn ficha(self) -> Ficha {
        match self {
            Self::TransKnight => Ficha {
                forca: 8,
                inteligencia: 4,
                destreza: 7,
                constituicao: 6,
                hp_base: 80,
                mp_base: 45,
                hp_por_nivel: 3,
                mp_por_nivel: 1,
            },
            Self::Foema => Ficha {
                forca: 5,
                inteligencia: 8,
                destreza: 5,
                constituicao: 5,
                hp_base: 60,
                mp_base: 65,
                hp_por_nivel: 1,
                mp_por_nivel: 3,
            },
            Self::BeastMaster => Ficha {
                forca: 6,
                inteligencia: 6,
                destreza: 9,
                constituicao: 5,
                hp_base: 70,
                mp_base: 55,
                hp_por_nivel: 1,
                mp_por_nivel: 2,
            },
            Self::Huntress => Ficha {
                forca: 8,
                inteligencia: 9,
                destreza: 13,
                constituicao: 6,
                hp_base: 75,
                mp_base: 60,
                hp_por_nivel: 2,
                mp_por_nivel: 1,
            },
        }
    }

    /// Estilo de combate documentado pelo papel da classe.
    #[must_use]
    pub const fn estilo(self) -> Estilo {
        match self {
            Self::TransKnight => Estilo::CorpoACorpo,
            Self::Foema => Estilo::Magia,
            Self::BeastMaster => Estilo::Hibrido,
            Self::Huntress => Estilo::Distancia,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_tem_exatamente_as_quatro_classes_sem_duplicata() {
        let mut nomes: Vec<_> = Classe::TODAS.iter().map(|c| c.nome()).collect();
        nomes.sort_unstable();
        nomes.dedup();
        assert_eq!(nomes.len(), 4);
    }

    #[test]
    fn cada_classe_tem_estilo_proprio() {
        assert_eq!(Classe::TransKnight.estilo(), Estilo::CorpoACorpo);
        assert_eq!(Classe::Foema.estilo(), Estilo::Magia);
        assert_eq!(Classe::BeastMaster.estilo(), Estilo::Hibrido);
        assert_eq!(Classe::Huntress.estilo(), Estilo::Distancia);
    }
}
