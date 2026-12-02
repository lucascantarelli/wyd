//! Cena: nome e limites do plano (`WYDCORE-F1`).
//!
//! A cena desta fatia é o **contêiner** de limites que o tick usa para não deixar entidade
//! sair do plano. Mapa, colisão e tiles são de `RF-CORE-003` e dependem do catálogo de
//! mapas, que não existe (`wyd-db` §seeds bloqueados); por isso não há colisão aqui, e a
//! ausência é declarada em vez de inventada.

use crate::entities::Ponto;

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
