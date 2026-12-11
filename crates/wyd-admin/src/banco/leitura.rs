//! SQL das rotas de leitura (`G1`).
//!
//! Tudo aqui é `SELECT`, sem transação e sem idempotência: leitura pública não grava, não audita
//! e não reserva chave. A consulta roda no pool do `wyd_admin`, com prazo de
//! [`crate::leitura::PRAZO_LEITURA`] e os mesmos quatro erros do contrato.
//!
//! As datas saem em RFC 3339 (`to_char(… AT TIME ZONE 'UTC')`) e os `bigint` saem como texto, que
//! é a forma que o portal já consumia. Nenhuma rota devolve conta, e-mail, IP, sessão, hash ou ouro.
//! Todo `SELECT` é literal: nenhuma consulta nasce de concatenação de entrada.

use super::Banco;
use crate::leitura::{
    Armaria, Busca, BuscaGuia, BuscaItem, BuscaMapa, Equipamento, ErroLeitura, FichaItem, Guia,
    GuiaResumo, Home, Lancamento, Mapa, Noticia, NoticiaResumo, PersonagemPublico, Ranking,
    SkillPublica, PRAZO_LEITURA,
};
use sqlx::postgres::PgPool;
use tokio::time::timeout;

/// Linha da ficha do item.
type LinhaItem = (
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

/// Linha do cabeçalho público do personagem.
type LinhaArmaria = (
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

/// Linha de equipamento público.
type LinhaEquipamento = (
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

/// Linha de skill pública.
type LinhaSkill = (i32, i32, i32, Option<String>, Option<String>);

const SQL_HOME: &str = "SELECT characters, accounts, online FROM portal.v_home_stats";

const SQL_NOTICIAS: &str = "SELECT id::text, slug, title, summary,
            to_char(published_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
            pinned
       FROM portal.news
      WHERE status = 'published' AND published_at <= now()
      ORDER BY pinned DESC, published_at DESC
      LIMIT $1";

const SQL_NOTICIA: &str = "SELECT slug, title, summary, body_md,
            to_char(published_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
       FROM portal.news
      WHERE slug = $1 AND status = 'published' AND published_at <= now()";

const SQL_RANKING: &str = "SELECT id::text, name, class::int, level::int, exp::text, guild_name
       FROM portal.v_ranking
      ORDER BY level DESC, exp DESC, name
      LIMIT $1";

const SQL_LAUNCHER: &str = "SELECT version, channel, manifest_url, manifest_sha256::text, notes_md,
            to_char(released_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
       FROM portal.launcher_release
      WHERE status = 'published' AND released_at <= now()
      ORDER BY released_at DESC
      LIMIT 1";

const SQL_GUIAS: &str = "SELECT slug, category, title,
            to_char(published_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
       FROM portal.guide
      WHERE status = 'published' AND published_at <= now()
        AND ($1::text IS NULL OR category = $1)
      ORDER BY category, title";

const SQL_GUIA: &str = "SELECT slug, category, title, body_md,
            to_char(published_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
       FROM portal.guide
      WHERE slug = $1 AND status = 'published' AND published_at <= now()";

const SQL_ITEM: &str = "SELECT s.item_index::int, s.name, s.kind_slug, s.grade::int,
            coalesce(s.effect_names, '{}'::text[]),
            coalesce((SELECT array_agg(coalesce(f.name, u.slug) ORDER BY u.ord)
               FROM unnest(s.effect_names) WITH ORDINALITY AS u(slug, ord)
               LEFT JOIN content.item_effect f ON f.slug = u.slug), '{}'::text[]),
            s.req_level::int, s.req_str::int, s.req_int::int, s.req_dex::int, s.req_con::int,
            s.stat_source
       FROM content.v_item_sheet s
      WHERE s.item_index = $1";

const SQL_ATLAS: &str = "SELECT m.map_id::int, m.name, m.region_id::text,
            (SELECT json_agg(json_build_object('id', t.id::text,
                      'to_map_id', t.to_map_id::int,
                      'to_x', t.to_x::int, 'to_y', t.to_y::int) ORDER BY t.id)
               FROM content.teleport_route t
              WHERE t.from_map_id = m.map_id)::text
       FROM content.map_definition m
      ORDER BY m.map_id";

const SQL_BUSCA_ITENS: &str = "SELECT item_index::int, name FROM content.item_catalog
      WHERE enabled AND (name ILIKE $1 OR name_fold LIKE lower($1))
      ORDER BY name LIMIT 20";

const SQL_BUSCA_GUIAS: &str = "SELECT slug, title FROM portal.guide
      WHERE status = 'published' AND title ILIKE $1
      ORDER BY title LIMIT 20";

const SQL_BUSCA_MAPAS: &str = "SELECT map_id::int, name FROM content.map_definition
      WHERE name ILIKE $1 ORDER BY name LIMIT 20";

const SQL_ARMARIA: &str = "SELECT character_id::text, name, class::int, level::int, tier,
            content_version::int, guild_id::text, guild_name, guild_role
       FROM portal.v_character_armory WHERE character_id = $1::bigint";

const SQL_EQUIPAMENTO: &str = "SELECT e.slot::int, e.item_index::int, e.qty::int, e.refine::int,
            e.ancient, e.gem_effect::int, e.gem_value::int, e.flags::int,
            s.name, s.kind_slug, s.grade::int, s.effect_names,
            (SELECT array_agg(coalesce(f.name, u.slug) ORDER BY u.ord)
               FROM unnest(s.effect_names) WITH ORDINALITY AS u(slug, ord)
               LEFT JOIN content.item_effect f ON f.slug = u.slug),
            s.stat_source
       FROM portal.v_character_equipment e
       LEFT JOIN content.v_item_sheet s ON s.item_index = e.item_index
      WHERE e.character_id = $1::bigint
      ORDER BY e.slot";

const SQL_SKILLS: &str = "SELECT v.category::int, v.skill_index::int, v.mastery::int, c.name, l.name
       FROM portal.v_character_skill v
       LEFT JOIN content.skill_catalog c ON c.skill_index = v.skill_index
       LEFT JOIN content.skill_lineage l ON l.slug = c.lineage_slug AND l.enabled
      WHERE v.character_id = $1::bigint
      ORDER BY v.category, v.skill_index";

impl Banco {
    /// Contagem da home (`portal.v_home_stats`).
    pub(crate) async fn leitura_home(&self) -> Result<Home, ErroLeitura> {
        let (characters, accounts, online) = executar_um::<(i32, i32, i32)>(&self.pool, SQL_HOME).await?;
        Ok(Home {
            characters,
            accounts,
            online,
            measured_at: instante_utc(),
        })
    }

    /// Notícias publicadas, fixadas primeiro.
    pub(crate) async fn leitura_noticias(
        &self,
        limite: i64,
    ) -> Result<Vec<NoticiaResumo>, ErroLeitura> {
        let linhas: Vec<(String, String, String, String, String, bool)> =
            executar_varios(&self.pool, SQL_NOTICIAS, limite).await?;
        Ok(linhas
            .into_iter()
            .map(
                |(id, slug, title, summary, publicado, pinned)| NoticiaResumo {
                    id,
                    slug,
                    title,
                    summary,
                    published_at: publicado,
                    pinned,
                },
            )
            .collect())
    }

    /// Uma notícia publicada, pelo `slug`.
    pub(crate) async fn leitura_noticia(&self, slug: &str) -> Result<Noticia, ErroLeitura> {
        let linha: Option<(String, String, String, String, String)> =
            executar_opcional(&self.pool, SQL_NOTICIA, slug).await?;
        let linha = linha.ok_or(ErroLeitura::Ausente)?;
        Ok(Noticia {
            slug: linha.0,
            title: linha.1,
            summary: linha.2,
            body_md: linha.3,
            published_at: linha.4,
        })
    }

    /// Ranking público por nível e experiência.
    pub(crate) async fn leitura_ranking(&self, limite: i64) -> Result<Vec<Ranking>, ErroLeitura> {
        let linhas: Vec<(String, String, i32, i32, String, Option<String>)> =
            executar_varios(&self.pool, SQL_RANKING, limite).await?;
        Ok(linhas
            .into_iter()
            .map(
                |(id, name, class, level, exp, guild_name)| Ranking {
                    id,
                    name,
                    class,
                    level,
                    exp,
                    guild_name,
                },
            )
            .collect())
    }

    /// Release publicada mais recente do launcher.
    pub(crate) async fn leitura_launcher(&self) -> Result<Option<Lancamento>, ErroLeitura> {
        let linha: Option<(String, String, String, String, String, String)> =
            executar_um_opcional(&self.pool, SQL_LAUNCHER).await?;
        Ok(linha.map(
            |(version, channel, manifest_url, manifest_sha256, notes_md, released_at)| Lancamento {
                version,
                channel,
                manifest_url,
                manifest_sha256,
                notes_md,
                released_at,
            },
        ))
    }

    /// Guias publicados, opcionalmente por categoria.
    pub(crate) async fn leitura_guias(
        &self,
        categoria: Option<&str>,
    ) -> Result<Vec<GuiaResumo>, ErroLeitura> {
        let filtro: Option<String> = categoria.map(str::to_string);
        let linhas: Vec<(String, String, String, String)> =
            executar_varios(&self.pool, SQL_GUIAS, filtro).await?;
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
    pub(crate) async fn leitura_guia(&self, slug: &str) -> Result<Guia, ErroLeitura> {
        let linha: Option<(String, String, String, String, String)> =
            executar_opcional(&self.pool, SQL_GUIA, slug).await?;
        let linha = linha.ok_or(ErroLeitura::Ausente)?;
        Ok(Guia {
            slug: linha.0,
            category: linha.1,
            title: linha.2,
            body_md: linha.3,
            published_at: linha.4,
        })
    }

    /// Ficha do item, com o nome de cada símbolo de efeito.
    pub(crate) async fn leitura_item(&self, indice: i32) -> Result<FichaItem, ErroLeitura> {
        let linha: Option<LinhaItem> = executar_opcional(&self.pool, SQL_ITEM, indice).await?;
        let linha = linha.ok_or(ErroLeitura::Ausente)?;
        Ok(FichaItem {
            item_index: linha.0,
            name: linha.1,
            kind_slug: linha.2,
            grade: linha.3,
            effect_names: linha.4,
            effect_labels: linha.5,
            req_level: linha.6,
            req_str: linha.7,
            req_int: linha.8,
            req_dex: linha.9,
            req_con: linha.10,
            stat_source: linha.11,
        })
    }

    /// Atlas: mapas do catálogo, com as rotas que saem de cada um.
    pub(crate) async fn leitura_atlas(&self) -> Result<Vec<Mapa>, ErroLeitura> {
        let linhas: Vec<(i32, String, Option<String>, Option<String>)> =
            executar_um_varios(&self.pool, SQL_ATLAS).await?;
        linhas
            .into_iter()
            .map(|(map_id, name, region_id, teleports)| {
                let teleports = teleports
                    .and_then(|texto| serde_json::from_str::<serde_json::Value>(&texto).ok())
                    .unwrap_or_else(|| serde_json::Value::Array(Vec::new()));
                Ok(Mapa {
                    map_id,
                    name,
                    region_id,
                    teleports,
                })
            })
            .collect()
    }

    /// Busca pública em item, guia e mapa.
    pub(crate) async fn leitura_busca(&self, termo: &str) -> Result<Busca, ErroLeitura> {
        let padrao = format!("%{}%", termo.trim());
        let itens: Vec<(i32, String)> =
            executar_varios(&self.pool, SQL_BUSCA_ITENS, padrao.as_str()).await?;
        let guias: Vec<(String, String)> =
            executar_varios(&self.pool, SQL_BUSCA_GUIAS, padrao.as_str()).await?;
        let mapas: Vec<(i32, String)> =
            executar_varios(&self.pool, SQL_BUSCA_MAPAS, padrao.as_str()).await?;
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

    /// Ficha pública do personagem: cabeçalho, equipamento e skills.
    pub(crate) async fn leitura_armaria(&self, id: &str) -> Result<Armaria, ErroLeitura> {
        let cabecalho: Option<LinhaArmaria> = executar_opcional(&self.pool, SQL_ARMARIA, id).await?;
        let cabecalho = cabecalho.ok_or(ErroLeitura::Ausente)?;
        let equipamento: Vec<LinhaEquipamento> =
            executar_varios(&self.pool, SQL_EQUIPAMENTO, id).await?;
        let skills: Vec<LinhaSkill> = executar_varios(&self.pool, SQL_SKILLS, id).await?;
        Ok(Armaria {
            character: PersonagemPublico {
                character_id: cabecalho.0,
                name: cabecalho.1,
                class: cabecalho.2,
                level: cabecalho.3,
                tier: cabecalho.4,
                content_version: cabecalho.5,
                guild_id: cabecalho.6,
                guild_name: cabecalho.7,
                guild_role: cabecalho.8,
            },
            equipment: equipamento
                .into_iter()
                .map(|linha| Equipamento {
                    slot: linha.0,
                    item_index: linha.1,
                    qty: linha.2,
                    refine: linha.3,
                    ancient: linha.4,
                    gem_effect: linha.5,
                    gem_value: linha.6,
                    flags: linha.7,
                    name: linha.8,
                    kind_slug: linha.9,
                    grade: linha.10,
                    effect_names: linha.11,
                    effect_labels: linha.12,
                    stat_source: linha.13,
                })
                .collect(),
            skills: skills
                .into_iter()
                .map(|(category, skill_index, mastery, name, lineage_name)| SkillPublica {
                    category,
                    skill_index,
                    mastery,
                    name,
                    lineage_name,
                })
                .collect(),
        })
    }
}

async fn executar_um<T>(pool: &PgPool, sql: &'static str) -> Result<T, ErroLeitura>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
{
    let consulta = sqlx::query_as::<_, T>(sql).fetch_one(pool);
    timeout(PRAZO_LEITURA, consulta)
        .await
        .map_err(|_| ErroLeitura::Prazo)?
        .map_err(|_| ErroLeitura::Banco)
}

async fn executar_um_opcional<T>(pool: &PgPool, sql: &'static str) -> Result<Option<T>, ErroLeitura>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
{
    let consulta = sqlx::query_as::<_, T>(sql).fetch_optional(pool);
    timeout(PRAZO_LEITURA, consulta)
        .await
        .map_err(|_| ErroLeitura::Prazo)?
        .map_err(|_| ErroLeitura::Banco)
}

async fn executar_um_varios<T>(pool: &PgPool, sql: &'static str) -> Result<Vec<T>, ErroLeitura>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
{
    let consulta = sqlx::query_as::<_, T>(sql).fetch_all(pool);
    timeout(PRAZO_LEITURA, consulta)
        .await
        .map_err(|_| ErroLeitura::Prazo)?
        .map_err(|_| ErroLeitura::Banco)
}

async fn executar_opcional<T, B>(
    pool: &PgPool,
    sql: &'static str,
    valor: B,
) -> Result<Option<T>, ErroLeitura>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
    B: for<'q> sqlx::Encode<'q, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send,
{
    let consulta = sqlx::query_as::<_, T>(sql).bind(valor).fetch_optional(pool);
    timeout(PRAZO_LEITURA, consulta)
        .await
        .map_err(|_| ErroLeitura::Prazo)?
        .map_err(|_| ErroLeitura::Banco)
}

async fn executar_varios<T, B>(
    pool: &PgPool,
    sql: &'static str,
    valor: B,
) -> Result<Vec<T>, ErroLeitura>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
    B: for<'q> sqlx::Encode<'q, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send,
{
    let consulta = sqlx::query_as::<_, T>(sql).bind(valor).fetch_all(pool);
    timeout(PRAZO_LEITURA, consulta)
        .await
        .map_err(|_| ErroLeitura::Prazo)?
        .map_err(|_| ErroLeitura::Banco)
}

/// Instante atual em RFC 3339 (UTC), sem dependência de `chrono`.
fn instante_utc() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracao| duracao.as_secs())
        .unwrap_or(0) as i64;
    let dias = segundos.div_euclid(86_400);
    let resto = segundos.rem_euclid(86_400);
    let (hora, minuto, segundo) = (resto / 3_600, (resto % 3_600) / 60, resto % 60);
    let (ano, mes, dia) = civil_from_days(dias);
    format!("{ano:04}-{mes:02}-{dia:02}T{hora:02}:{minuto:02}:{segundo:02}Z")
}

fn civil_from_days(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let ano = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if mes <= 2 { ano + 1 } else { ano }, mes, dia)
}
