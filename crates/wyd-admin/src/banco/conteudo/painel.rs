//! O que a home e o rodapé mostram: contagem do servidor, ranking e release do launcher.

use super::super::Banco;
use super::no_prazo;
use crate::acoes::conteudo::{ErroConteudo, Estatisticas, Lancamento, Ranking};

/// Uma linha de `v_home_stats`, com o instante medido pelo próprio banco.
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

impl Banco {
    /// Contagem de personagens, contas e sessões, medida no instante da consulta.
    pub(crate) async fn estatisticas(&self) -> Result<Estatisticas, ErroConteudo> {
        let (characters, accounts, online, measured_at): (i32, i32, i32, String) =
            no_prazo(sqlx::query_as(SQL_ESTATISTICAS).fetch_one(&self.pool)).await?;
        Ok(Estatisticas {
            characters,
            accounts,
            online,
            measured_at,
        })
    }

    /// Ranking público por nível e experiência.
    pub(crate) async fn ranking(&self, limite: i64) -> Result<Vec<Ranking>, ErroConteudo> {
        let linhas: Vec<(String, String, i32, i32, String, Option<String>)> = no_prazo(
            sqlx::query_as(SQL_RANKING)
                .bind(limite)
                .fetch_all(&self.pool),
        )
        .await?;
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
        let linha: Option<(String, String, String, String, String, String)> =
            no_prazo(sqlx::query_as(SQL_LAUNCHER).fetch_optional(&self.pool)).await?;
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
