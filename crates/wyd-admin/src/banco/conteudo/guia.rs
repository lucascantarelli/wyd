//! Guia publicado: lista por categoria e leitura por `slug`.

use super::super::Banco;
use super::no_prazo;
use crate::acoes::conteudo::{ErroConteudo, Guia, GuiaResumo};

const SQL_GUIAS: &str = concat!(
    "SELECT slug, category, title, ",
    dados_utc!("published_at"),
    " FROM portal.guide \
      WHERE status = 'published' AND published_at <= now() \
        AND ($1::text IS NULL OR category = $1) \
      ORDER BY category, title"
);

const SQL_GUIA: &str = concat!(
    "SELECT slug, category, title, body_md, ",
    dados_utc!("published_at"),
    " FROM portal.guide WHERE slug = $1 AND status = 'published' AND published_at <= now()"
);

impl Banco {
    /// Guias publicados, opcionalmente de uma categoria.
    pub(crate) async fn guias(
        &self,
        categoria: Option<&str>,
    ) -> Result<Vec<GuiaResumo>, ErroConteudo> {
        let filtro: Option<String> = categoria.map(str::to_string);
        let linhas: Vec<(String, String, String, String)> =
            no_prazo(sqlx::query_as(SQL_GUIAS).bind(filtro).fetch_all(&self.pool)).await?;
        Ok(linhas
            .into_iter()
            .map(|(slug, category, title, published_at)| GuiaResumo {
                slug,
                category,
                title,
                published_at,
            })
            .collect())
    }

    /// Um guia publicado, pelo `slug`.
    pub(crate) async fn guia(&self, slug: &str) -> Result<Guia, ErroConteudo> {
        let linha: Option<(String, String, String, String, String)> = no_prazo(
            sqlx::query_as(SQL_GUIA)
                .bind(slug)
                .fetch_optional(&self.pool),
        )
        .await?;
        let (slug, category, title, body_md, published_at) = linha.ok_or(ErroConteudo::Ausente)?;
        Ok(Guia {
            slug,
            category,
            title,
            body_md,
            published_at,
        })
    }
}
