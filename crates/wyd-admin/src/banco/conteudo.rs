//! Leitura pública do portal (`G1`).
//!
//! Tudo é `SELECT`: sem transação e sem idempotência. A partir da W4 o SQL mora
//! em `wyd_db::porta::conteudo`; este módulo só traduz a linha para o DTO do
//! contrato.

use super::Banco;
use crate::adaptadores::entrada::http::conteudo::dto::detalhe::{
    Busca, BuscaGuia, BuscaItem, BuscaMapa, Equipamento, FichaItem, FichaPersonagem, Mapa,
    PersonagemPublico, SkillPublica, Teleporte,
};
use crate::adaptadores::entrada::http::conteudo::dto::{
    Estatisticas, Guia, GuiaResumo, Lancamento, Noticia, NoticiaResumo, Ranking,
};
use crate::dominio::conteudo::consulta::BUSCA_LIMITE;
use crate::dominio::conteudo::erro::ErroConteudo;
use wyd_db::porta::conteudo::{self as sql, ErroConteudoDb};

fn map_erro(erro: ErroConteudoDb) -> ErroConteudo {
    match erro {
        ErroConteudoDb::Ausente => ErroConteudo::Ausente,
        ErroConteudoDb::Prazo => ErroConteudo::Prazo,
        ErroConteudoDb::Indisponivel => ErroConteudo::Indisponivel,
        ErroConteudoDb::Interno => ErroConteudo::Interno,
    }
}

impl Banco {
    /// Ficha pública do personagem; ausente ou apagado é `404`.
    pub(crate) async fn ficha_personagem(&self, id: &str) -> Result<FichaPersonagem, ErroConteudo> {
        let (cabecalho, equipamento, skills) = sql::ficha_personagem(self.pool().inner(), id)
            .await
            .map_err(map_erro)?;
        Ok(FichaPersonagem {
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
                .map(
                    |(category, skill_index, mastery, name, lineage_name)| SkillPublica {
                        category,
                        skill_index,
                        mastery,
                        name,
                        lineage_name,
                    },
                )
                .collect(),
        })
    }

    /// Ficha do item, com o nome de cada símbolo de efeito.
    pub(crate) async fn ficha_item(&self, indice: i32) -> Result<FichaItem, ErroConteudo> {
        let linha = sql::ficha_item(self.pool().inner(), indice)
            .await
            .map_err(map_erro)?;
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

    /// Atlas: mapas do catálogo, com as rotas de teleporte que saem de cada um.
    pub(crate) async fn mapas(&self) -> Result<Vec<Mapa>, ErroConteudo> {
        let linhas = sql::mapas(self.pool().inner()).await.map_err(map_erro)?;
        linhas
            .into_iter()
            .map(|(map_id, name, region_id, teleports)| {
                Ok(Mapa {
                    map_id,
                    name,
                    region_id,
                    teleports: match teleports {
                        Some(texto) => sql::de_json::<Vec<Teleporte>>(texto).map_err(map_erro)?,
                        None => Vec::new(),
                    },
                })
            })
            .collect()
    }

    /// Item, guia e mapa que casam com o padrão `LIKE` já escapado.
    pub(crate) async fn busca(&self, padrao: &str) -> Result<Busca, ErroConteudo> {
        let (itens, guias, mapas) = sql::busca(self.pool().inner(), padrao, BUSCA_LIMITE)
            .await
            .map_err(map_erro)?;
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

    /// Guias publicados, opcionalmente de uma categoria.
    pub(crate) async fn guias(
        &self,
        categoria: Option<&str>,
    ) -> Result<Vec<GuiaResumo>, ErroConteudo> {
        let linhas = sql::guias(self.pool().inner(), categoria)
            .await
            .map_err(map_erro)?;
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
        let (slug, category, title, body_md, published_at) = sql::guia(self.pool().inner(), slug)
            .await
            .map_err(map_erro)?;
        Ok(Guia {
            slug,
            category,
            title,
            body_md,
            published_at,
        })
    }

    /// Notícias publicadas, fixadas primeiro.
    pub(crate) async fn noticias(&self, limite: i64) -> Result<Vec<NoticiaResumo>, ErroConteudo> {
        let linhas = sql::noticias(self.pool().inner(), limite)
            .await
            .map_err(map_erro)?;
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
        let (slug, title, summary, body_md, published_at) = sql::noticia(self.pool().inner(), slug)
            .await
            .map_err(map_erro)?;
        Ok(Noticia {
            slug,
            title,
            summary,
            body_md,
            published_at,
        })
    }

    /// Contagem de personagens, contas e sessões, medida no instante da consulta.
    pub(crate) async fn estatisticas(&self) -> Result<Estatisticas, ErroConteudo> {
        let (characters, accounts, online, measured_at) = sql::estatisticas(self.pool().inner())
            .await
            .map_err(map_erro)?;
        Ok(Estatisticas {
            characters,
            accounts,
            online,
            measured_at,
        })
    }

    /// Ranking público por nível e experiência.
    pub(crate) async fn ranking(&self, limite: i64) -> Result<Vec<Ranking>, ErroConteudo> {
        let linhas = sql::ranking(self.pool().inner(), limite)
            .await
            .map_err(map_erro)?;
        Ok(linhas
            .into_iter()
            .map(|(id, name, class, level, exp, guild_name)| Ranking {
                id,
                name,
                class,
                level,
                exp,
                guild_name,
            })
            .collect())
    }

    /// Release publicada mais recente do launcher; sem release, `None`.
    pub(crate) async fn lancamento(&self) -> Result<Option<Lancamento>, ErroConteudo> {
        let linha = sql::lancamento(self.pool().inner())
            .await
            .map_err(map_erro)?;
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
}
