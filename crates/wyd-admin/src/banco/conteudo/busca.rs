//! Busca pública: uma consulta por bloco (item, guia, mapa), todas com o mesmo teto de linhas.

use super::super::Banco;
use super::no_prazo;
use crate::acoes::conteudo::{Busca, BuscaGuia, BuscaItem, BuscaMapa, ErroConteudo, BUSCA_LIMITE};

const SQL_ITENS: &str = "SELECT item_index::int, name FROM content.item_catalog \
      WHERE enabled AND (name ILIKE $1 OR name_fold LIKE lower($1)) ORDER BY name LIMIT $2";

const SQL_GUIAS: &str = "SELECT slug, title FROM portal.guide \
      WHERE status = 'published' AND title ILIKE $1 ORDER BY title LIMIT $2";

const SQL_MAPAS: &str = "SELECT map_id::int, name FROM content.map_definition \
      WHERE name ILIKE $1 ORDER BY name LIMIT $2";

impl Banco {
    /// Item, guia e mapa que casam com o padrão `LIKE` já escapado.
    pub(crate) async fn busca(&self, padrao: &str) -> Result<Busca, ErroConteudo> {
        let itens: Vec<(i32, String)> = no_prazo(
            sqlx::query_as(SQL_ITENS)
                .bind(padrao)
                .bind(BUSCA_LIMITE)
                .fetch_all(&self.pool),
        )
        .await?;
        let guias: Vec<(String, String)> = no_prazo(
            sqlx::query_as(SQL_GUIAS)
                .bind(padrao)
                .bind(BUSCA_LIMITE)
                .fetch_all(&self.pool),
        )
        .await?;
        let mapas: Vec<(i32, String)> = no_prazo(
            sqlx::query_as(SQL_MAPAS)
                .bind(padrao)
                .bind(BUSCA_LIMITE)
                .fetch_all(&self.pool),
        )
        .await?;
        Ok(Busca {
            items: itens
                .into_iter()
                .map(|(item_index, name)| BuscaItem { item_index, name })
                .collect(),
            guides: guias
                .into_iter()
                .map(|(slug, title)| BuscaGuia { slug, title })
                .collect(),
            maps: mapas
                .into_iter()
                .map(|(map_id, name)| BuscaMapa { map_id, name })
                .collect(),
        })
    }
}
