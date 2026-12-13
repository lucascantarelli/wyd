//! Consultas públicas de leitura do portal (`G1`).
//!
//! Tudo aqui é `SELECT`: sem transação, sem idempotência e sem escrita. As views
//! de `portal` correm com os direitos do dono, então o papel `wyd_admin` lê sem
//! `USAGE` em `game`. Todo `SELECT` é literal e todo `bigint` sai como texto.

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
        // `coalesce` externo: sem efeito nenhum o `array_agg` devolve `NULL`, e o contrato pede
        // lista vazia (`[]`), não `null` — decodificar `NULL` em `Vec<String>` dava `ADM_INTERNAL`.
        concat!(
            "coalesce((SELECT array_agg(coalesce(f.name, u.slug) ORDER BY u.ord) \
               FROM unnest(",
            stringify!($alias),
            ".effect_names) WITH ORDINALITY AS u(slug, ord) \
               LEFT JOIN content.item_effect f ON f.slug = u.slug), '{}'::text[])"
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

/// Linha do cabeçalho da ficha pública do personagem.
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

/// Linha de um item equipado na ficha pública.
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

/// Linha de uma skill aprendida na ficha pública.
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

/// Linha da ficha de um item do catálogo.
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

mod busca;
pub use busca::*;
