//! Notícia publicada: lista e leitura por `slug`.

use super::super::Banco;
use super::no_prazo;
use crate::acoes::conteudo::{ErroConteudo, Noticia, NoticiaResumo};

const SQL_NOTICIAS: &str = concat!(
    "SELECT id::text, slug, title, summary, ",
    dados_utc!("published_at"),
    ", pinned FROM portal.news \
      WHERE status = 'published' AND published_at <= now() \
      ORDER BY pinned DESC, published_at DESC LIMIT $1"
);

const SQL_NOTICIA: &str = concat!(
    "SELECT slug, title, summary, body_md, ",
    dados_utc!("published_at"),
    " FROM portal.news WHERE slug = $1 AND status = 'published' AND published_at <= now()"
);

impl Banco {
    /// Notícias publicadas, fixadas primeiro.
    pub(crate) async fn noticias(&self, limite: i64) -> Result<Vec<NoticiaResumo>, ErroConteudo> {
        let linhas: Vec<(String, String, String, String, String, bool)> = no_prazo(
            sqlx::query_as(SQL_NOTICIAS)
                .bind(limite)
                .fetch_all(&self.pool),
        )
        .await?;
        Ok(linhas
            .into_iter()
            .map(
                |(id, slug, title, summary, published_at, pinned)| NoticiaResumo {
                    id,
                    slug,
                    title,
                    summary,
                    published_at,
                    pinned,
                },
            )
            .collect())
    }

    /// Uma notícia publicada, pelo `slug`.
    pub(crate) async fn noticia(&self, slug: &str) -> Result<Noticia, ErroConteudo> {
        let linha: Option<(String, String, String, String, String)> = no_prazo(
            sqlx::query_as(SQL_NOTICIA)
                .bind(slug)
                .fetch_optional(&self.pool),
        )
        .await?;
        let (slug, title, summary, body_md, published_at) = linha.ok_or(ErroConteudo::Ausente)?;
        Ok(Noticia {
            slug,
            title,
            summary,
            body_md,
            published_at,
        })
    }
}
