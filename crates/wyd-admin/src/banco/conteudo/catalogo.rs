//! Catálogo do jogo que o portal mostra: ficha de item e atlas de mapas.

use super::super::Banco;
use super::{de_json, no_prazo};
use crate::acoes::conteudo::{ErroConteudo, FichaItem, Mapa, Teleporte};

/// Ficha do item: colunas de `content.v_item_sheet` mais o nome de cada efeito.
const SQL_FICHA_ITEM: &str = concat!(
    "SELECT s.item_index::int, s.name, s.kind_slug, s.grade::int, \
            coalesce(s.effect_names, '{}'::text[]), ",
    rotulos_efeito!(s),
    ", s.req_level::int, s.req_str::int, s.req_int::int, s.req_dex::int, s.req_con::int, \
            s.stat_source \
       FROM content.v_item_sheet s WHERE s.item_index = $1"
);

/// Mapas do catálogo, com as rotas que saem de cada um já agregadas.
const SQL_MAPAS: &str = "SELECT m.map_id::int, m.name, m.region_id::text, \
            (SELECT json_agg(json_build_object('id', t.id::text, \
                      'to_map_id', t.to_map_id::int, \
                      'to_x', t.to_x::int, 'to_y', t.to_y::int) ORDER BY t.id)::text \
               FROM content.teleport_route t WHERE t.from_map_id = m.map_id) \
       FROM content.map_definition m ORDER BY m.map_id";

/// Linha da ficha do item, na ordem de [`SQL_FICHA_ITEM`].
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

impl Banco {
    /// Ficha do item, com o nome de cada símbolo de efeito.
    pub(crate) async fn ficha_item(&self, indice: i32) -> Result<FichaItem, ErroConteudo> {
        let linha: Option<LinhaItem> = no_prazo(
            sqlx::query_as(SQL_FICHA_ITEM)
                .bind(indice)
                .fetch_optional(&self.pool),
        )
        .await?;
        let (
            item_index,
            name,
            kind_slug,
            grade,
            effect_names,
            effect_labels,
            req_level,
            req_str,
            req_int,
            req_dex,
            req_con,
            stat_source,
        ) = linha.ok_or(ErroConteudo::Ausente)?;
        Ok(FichaItem {
            item_index,
            name,
            kind_slug,
            grade,
            effect_names,
            effect_labels,
            req_level,
            req_str,
            req_int,
            req_dex,
            req_con,
            stat_source,
        })
    }

    /// Atlas: mapas do catálogo, com as rotas de teleporte que saem de cada um.
    pub(crate) async fn mapas(&self) -> Result<Vec<Mapa>, ErroConteudo> {
        let linhas: Vec<(i32, String, Option<String>, Option<String>)> =
            no_prazo(sqlx::query_as(SQL_MAPAS).fetch_all(&self.pool)).await?;
        linhas
            .into_iter()
            .map(|(map_id, name, region_id, teleports)| {
                Ok(Mapa {
                    map_id,
                    name,
                    region_id,
                    teleports: match teleports {
                        Some(texto) => de_json::<Vec<Teleporte>>(texto)?,
                        None => Vec::new(),
                    },
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn toda_consulta_e_literal() {
        for sql in [SQL_FICHA_ITEM, SQL_MAPAS] {
            assert!(sql.starts_with("SELECT "), "{sql}");
            assert!(!sql.contains("{}"), "sem formatação em runtime: {sql}");
        }
    }
}
