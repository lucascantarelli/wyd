//! Limites retangulares da cena (`WYDCORE-F1`, `C2`).

use crate::modelo::posicao::Ponto;

/// Cena com nome e limites retangulares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cena {
    /// Nome da cena, como publicado pelo catálogo quando ele existir.
    pub nome: String,
    /// Quantidade de colunas; o plano válido é `0..largura`.
    pub largura: i32,
    /// Quantidade de linhas; o plano válido é `0..altura`.
    pub altura: i32,
}

impl Cena {
    /// Cria a cena. Dimensão negativa é tratada como zero por [`Cena::limitar`].
    pub fn nova(nome: impl Into<String>, largura: i32, altura: i32) -> Self {
        Self {
            nome: nome.into(),
            largura,
            altura,
        }
    }

    /// `true` quando o ponto está dentro do plano.
    pub fn contem(&self, ponto: Ponto) -> bool {
        ponto.x >= 0
            && ponto.y >= 0
            && ponto.x < self.largura.max(0)
            && ponto.y < self.altura.max(0)
    }

    /// Traz o ponto para dentro do plano, sem alterar o que já está dentro.
    pub fn limitar(&self, ponto: Ponto) -> Ponto {
        let max_x = (self.largura - 1).max(0);
        let max_y = (self.altura - 1).max(0);
        Ponto {
            x: ponto.x.clamp(0, max_x),
            y: ponto.y.clamp(0, max_y),
        }
    }
}
