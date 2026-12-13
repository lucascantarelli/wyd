use super::ErroConteudoDb;
use super::*;
use sqlx::PgPool;

/// Busca itens, guias e mapas por nome; devolve três listas curtas.
pub async fn busca(
    pool: &PgPool,
    padrao: &str,
    limite: i64,
) -> Result<
    (
        Vec<(i32, String)>,
        Vec<(String, String)>,
        Vec<(i32, String)>,
    ),
    ErroConteudoDb,
> {
    let itens: Vec<(i32, String)> = no_prazo(
        sqlx::query_as(SQL_BUSCA_ITENS)
            .bind(padrao)
            .bind(limite)
            .fetch_all(pool),
    )
    .await?;
    let guias: Vec<(String, String)> = no_prazo(
        sqlx::query_as(SQL_BUSCA_GUIAS)
            .bind(padrao)
            .bind(limite)
            .fetch_all(pool),
    )
    .await?;
    let mapas: Vec<(i32, String)> = no_prazo(
        sqlx::query_as(SQL_BUSCA_MAPAS)
            .bind(padrao)
            .bind(limite)
            .fetch_all(pool),
    )
    .await?;
    Ok((itens, guias, mapas))
}

// Guia ------------------------------------------------------------------------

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

/// Guias publicados, opcionalmente de uma categoria.
pub async fn guias(
    pool: &PgPool,
    categoria: Option<&str>,
) -> Result<Vec<(String, String, String, String)>, ErroConteudoDb> {
    let filtro: Option<String> = categoria.map(str::to_string);
    no_prazo(sqlx::query_as(SQL_GUIAS).bind(filtro).fetch_all(pool)).await
}

/// Um guia publicado, pelo `slug`.
pub async fn guia(
    pool: &PgPool,
    slug: &str,
) -> Result<(String, String, String, String, String), ErroConteudoDb> {
    let linha: Option<(String, String, String, String, String)> =
        no_prazo(sqlx::query_as(SQL_GUIA).bind(slug).fetch_optional(pool)).await?;
    linha.ok_or(ErroConteudoDb::Ausente)
}

// Notícia ---------------------------------------------------------------------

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

/// Notícias publicadas, fixadas primeiro.
pub async fn noticias(
    pool: &PgPool,
    limite: i64,
) -> Result<Vec<(String, String, String, String, String, bool)>, ErroConteudoDb> {
    no_prazo(sqlx::query_as(SQL_NOTICIAS).bind(limite).fetch_all(pool)).await
}

/// Uma notícia publicada, pelo `slug`.
pub async fn noticia(
    pool: &PgPool,
    slug: &str,
) -> Result<(String, String, String, String, String), ErroConteudoDb> {
    let linha: Option<(String, String, String, String, String)> =
        no_prazo(sqlx::query_as(SQL_NOTICIA).bind(slug).fetch_optional(pool)).await?;
    linha.ok_or(ErroConteudoDb::Ausente)
}

// Painel ----------------------------------------------------------------------

const SQL_ESTATISTICAS: &str = concat!(
    "SELECT characters, accounts, online, ",
    dados_utc!("now()"),
    " FROM portal.v_home_stats"
);

const SQL_RANKING: &str = "SELECT id::text, name, class::int, level::int, exp::text, guild_name \
      FROM portal.v_ranking ORDER BY level DESC, exp DESC, name LIMIT $1";

const SQL_LAUNCHER: &str = concat!(
    "SELECT version, channel, manifest_url, manifest_sha256::text, notes_md, ",
    dados_utc!("released_at"),
    " FROM portal.launcher_release \
      WHERE status = 'published' AND released_at <= now() \
      ORDER BY released_at DESC LIMIT 1"
);

/// Contagem de personagens, contas e sessões, medida no banco.
pub async fn estatisticas(pool: &PgPool) -> Result<(i32, i32, i32, String), ErroConteudoDb> {
    no_prazo(sqlx::query_as(SQL_ESTATISTICAS).fetch_one(pool)).await
}

/// Ranking público por nível e experiência.
pub async fn ranking(
    pool: &PgPool,
    limite: i64,
) -> Result<Vec<(String, String, i32, i32, String, Option<String>)>, ErroConteudoDb> {
    no_prazo(sqlx::query_as(SQL_RANKING).bind(limite).fetch_all(pool)).await
}

/// Release publicada mais recente do launcher; sem release, `None`.
pub async fn lancamento(
    pool: &PgPool,
) -> Result<Option<(String, String, String, String, String, String)>, ErroConteudoDb> {
    no_prazo(sqlx::query_as(SQL_LAUNCHER).fetch_optional(pool)).await
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Remove os literais SQL entre aspas simples.
    ///
    /// `'{}'::text[]` é um array vazio do PostgreSQL, não um marcador de formatação.
    fn sem_literais(sql: &str) -> String {
        let mut saida = String::with_capacity(sql.len());
        let mut dentro = false;
        for c in sql.chars() {
            if c == '\'' {
                dentro = !dentro;
            } else if !dentro {
                saida.push(c);
            }
        }
        saida
    }

    #[test]
    fn toda_consulta_e_literal() {
        for sql in [
            SQL_CABECALHO,
            SQL_EQUIPAMENTO,
            SQL_SKILLS,
            SQL_FICHA_ITEM,
            SQL_MAPAS,
            SQL_BUSCA_ITENS,
            SQL_BUSCA_GUIAS,
            SQL_BUSCA_MAPAS,
            SQL_GUIAS,
            SQL_GUIA,
            SQL_NOTICIAS,
            SQL_NOTICIA,
            SQL_ESTATISTICAS,
            SQL_RANKING,
            SQL_LAUNCHER,
        ] {
            assert!(sql.starts_with("SELECT "), "{sql}");
            assert!(
                !sem_literais(sql).contains("{}"),
                "sem formatação em runtime: {sql}"
            );
        }
        // Marcador fora de literal continua reprovando.
        assert!(sem_literais("SELECT $1, '{}'::text[], {}").contains("{}"));
    }
}

#[cfg(test)]
mod testes_erro {
    use super::*;

    #[test]
    fn banco_fora_do_ar_e_indisponivel() {
        assert_eq!(
            de_sqlx(sqlx::Error::PoolClosed),
            ErroConteudoDb::Indisponivel
        );
        assert_eq!(
            de_sqlx(sqlx::Error::PoolTimedOut),
            ErroConteudoDb::Indisponivel
        );
    }

    #[test]
    fn consulta_defeituosa_nao_e_indisponibilidade() {
        assert_eq!(de_sqlx(sqlx::Error::RowNotFound), ErroConteudoDb::Interno);
        assert_eq!(
            de_sqlx(sqlx::Error::Protocol("x".into())),
            ErroConteudoDb::Interno
        );
    }

    #[test]
    fn json_do_banco_invalido_e_erro_interno() {
        let certo: Result<Vec<serde_json::Value>, _> = de_json("[]".to_string());
        assert_eq!(
            certo.expect("lista vazia é válida"),
            Vec::<serde_json::Value>::new()
        );
        let errado: Result<Vec<serde_json::Value>, _> = de_json("não é json".to_string());
        assert_eq!(errado.err(), Some(ErroConteudoDb::Interno));
    }
}
