//! Consultas públicas de leitura do portal (`G1`).
//!
//! Tudo aqui é `SELECT`: sem transação, sem idempotência e sem escrita. As views
//! de `portal` correm com os direitos do dono, então o papel `wyd_admin` lê sem
//! `USAGE` em `game`. Todo `SELECT` é literal e todo `bigint` sai como texto.
#![allow(missing_docs)]

use serde::de::DeserializeOwned;
use sqlx::PgPool;
use std::future::Future;
use std::time::Duration;

/// Prazo de uma consulta de leitura no processo.
pub const PRAZO: Duration = Duration::from_secs(2);

/// Falha de uma consulta de leitura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroConteudoDb {
    /// Linha ausente (`404`).
    Ausente,
    /// Consulta passou do prazo (`500`).
    Prazo,
    /// Pool fechado, esgotado ou sem conexão (`503`).
    Indisponivel,
    /// Consulta defeituosa ou JSON inválido (`500`).
    Interno,
}

/// Expressão SQL que devolve um `TIMESTAMPTZ` como RFC 3339 em UTC.
macro_rules! dados_utc {
    ($coluna:expr) => {
        concat!(
            "to_char(",
            $coluna,
            " AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')"
        )
    };
}

/// Nomes dos símbolos de efeito, na ordem de `effect_names`.
macro_rules! rotulos_efeito {
    ($alias:ident) => {
        concat!(
            "(SELECT array_agg(coalesce(f.name, u.slug) ORDER BY u.ord) \
               FROM unnest(",
            stringify!($alias),
            ".effect_names) WITH ORDINALITY AS u(slug, ord) \
               LEFT JOIN content.item_effect f ON f.slug = u.slug)"
        )
    };
}

async fn no_prazo<T, F>(consulta: F) -> Result<T, ErroConteudoDb>
where
    F: Future<Output = Result<T, sqlx::Error>>,
{
    match tokio::time::timeout(PRAZO, consulta).await {
        Err(_) => Err(ErroConteudoDb::Prazo),
        Ok(Err(erro)) => Err(de_sqlx(erro)),
        Ok(Ok(valor)) => Ok(valor),
    }
}

fn de_sqlx(erro: sqlx::Error) -> ErroConteudoDb {
    match erro {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            ErroConteudoDb::Indisponivel
        }
        _ => ErroConteudoDb::Interno,
    }
}

/// Converte o JSON agregado pelo banco em tipo do contrato.
pub fn de_json<T>(texto: String) -> Result<T, ErroConteudoDb>
where
    T: DeserializeOwned,
{
    serde_json::from_str(&texto).map_err(|_| ErroConteudoDb::Interno)
}

// Armaria ---------------------------------------------------------------------

const SQL_CABECALHO: &str = "SELECT character_id::text, name, class::int, level::int, tier, \
            content_version::int, guild_id::text, guild_name, guild_role \
       FROM portal.v_character_armory WHERE character_id = $1::bigint";

const SQL_EQUIPAMENTO: &str = concat!(
    "SELECT e.slot::int, e.item_index::int, e.qty::int, e.refine::int, e.ancient, \
            e.gem_effect::int, e.gem_value::int, e.flags::int, \
            s.name, s.kind_slug, s.grade::int, s.effect_names, ",
    rotulos_efeito!(s),
    ", s.stat_source \
       FROM portal.v_character_equipment e \
       LEFT JOIN content.v_item_sheet s ON s.item_index = e.item_index \
      WHERE e.character_id = $1::bigint ORDER BY e.slot"
);

const SQL_SKILLS: &str =
    "SELECT v.category::int, v.skill_index::int, v.mastery::int, c.name, l.name \
       FROM portal.v_character_skill v \
       LEFT JOIN content.skill_catalog c ON c.skill_index = v.skill_index \
       LEFT JOIN content.skill_lineage l ON l.slug = c.lineage_slug AND l.enabled \
      WHERE v.character_id = $1::bigint ORDER BY v.category, v.skill_index";

pub type LinhaCabecalho = (
    String,
    String,
    i32,
    i32,
    String,
    i32,
    Option<String>,
    Option<String>,
    Option<String>,
);

pub type LinhaEquipamento = (
    i32,
    i32,
    i32,
    i32,
    bool,
    i32,
    i32,
    i32,
    Option<String>,
    Option<String>,
    Option<i32>,
    Option<Vec<String>>,
    Option<Vec<String>>,
    Option<String>,
);

pub type LinhaSkill = (i32, i32, i32, Option<String>, Option<String>);

/// Cabeçalho, equipamento e skills da ficha pública; ausente é `Ausente`.
pub async fn ficha_personagem(
    pool: &PgPool,
    id: &str,
) -> Result<(LinhaCabecalho, Vec<LinhaEquipamento>, Vec<LinhaSkill>), ErroConteudoDb> {
    let cabecalho: Option<LinhaCabecalho> =
        no_prazo(sqlx::query_as(SQL_CABECALHO).bind(id).fetch_optional(pool)).await?;
    let cabecalho = cabecalho.ok_or(ErroConteudoDb::Ausente)?;
    let equipamento: Vec<LinhaEquipamento> =
        no_prazo(sqlx::query_as(SQL_EQUIPAMENTO).bind(id).fetch_all(pool)).await?;
    let skills: Vec<LinhaSkill> =
        no_prazo(sqlx::query_as(SQL_SKILLS).bind(id).fetch_all(pool)).await?;
    Ok((cabecalho, equipamento, skills))
}

// Catálogo --------------------------------------------------------------------

const SQL_FICHA_ITEM: &str = concat!(
    "SELECT s.item_index::int, s.name, s.kind_slug, s.grade::int, \
            coalesce(s.effect_names, '{}'::text[]), ",
    rotulos_efeito!(s),
    ", s.req_level::int, s.req_str::int, s.req_int::int, s.req_dex::int, s.req_con::int, \
            s.stat_source \
       FROM content.v_item_sheet s WHERE s.item_index = $1"
);

const SQL_MAPAS: &str = "SELECT m.map_id::int, m.name, m.region_id::text, \
            (SELECT json_agg(json_build_object('id', t.id::text, \
                      'to_map_id', t.to_map_id::int, \
                      'to_x', t.to_x::int, 'to_y', t.to_y::int) ORDER BY t.id)::text \
               FROM content.teleport_route t WHERE t.from_map_id = m.map_id) \
       FROM content.map_definition m ORDER BY m.map_id";

pub type LinhaItem = (
    i32,
    String,
    Option<String>,
    i32,
    Vec<String>,
    Vec<String>,
    i32,
    i32,
    i32,
    i32,
    i32,
    String,
);

/// Ficha do item, com o nome de cada símbolo de efeito.
pub async fn ficha_item(pool: &PgPool, indice: i32) -> Result<LinhaItem, ErroConteudoDb> {
    let linha: Option<LinhaItem> = no_prazo(
        sqlx::query_as(SQL_FICHA_ITEM)
            .bind(indice)
            .fetch_optional(pool),
    )
    .await?;
    linha.ok_or(ErroConteudoDb::Ausente)
}

/// Atlas: mapas e as rotas de teleporte que saem de cada um.
pub async fn mapas(
    pool: &PgPool,
) -> Result<Vec<(i32, String, Option<String>, Option<String>)>, ErroConteudoDb> {
    no_prazo(sqlx::query_as(SQL_MAPAS).fetch_all(pool)).await
}

// Busca -----------------------------------------------------------------------

const SQL_BUSCA_ITENS: &str = "SELECT item_index::int, name FROM content.item_catalog \
      WHERE enabled AND (name ILIKE $1 OR name_fold LIKE lower($1)) ORDER BY name LIMIT $2";

const SQL_BUSCA_GUIAS: &str = "SELECT slug, title FROM portal.guide \
      WHERE status = 'published' AND title ILIKE $1 ORDER BY title LIMIT $2";

const SQL_BUSCA_MAPAS: &str = "SELECT map_id::int, name FROM content.map_definition \
      WHERE name ILIKE $1 ORDER BY name LIMIT $2";

/// Item, guia e mapa que casam com o padrão `LIKE` já escapado.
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
