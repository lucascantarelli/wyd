//! Porta de leitura dos recursos públicos: o que a aplicação precisa do banco.

use crate::adaptadores::entrada::http::conteudo::dto::detalhe::Busca;
use crate::adaptadores::entrada::http::conteudo::dto::detalhe::{FichaItem, FichaPersonagem, Mapa};
use crate::adaptadores::entrada::http::conteudo::dto::{
    Estatisticas, Guia, GuiaResumo, Lancamento, Noticia, NoticiaResumo, Ranking,
};
use crate::dominio::conteudo::erro::ErroConteudo;
use async_trait::async_trait;

/// Leitura dos recursos públicos.
#[async_trait]
pub trait Leitura: Send + Sync {
    /// Ficha pública do personagem.
    async fn ficha_personagem(&self, id: &str) -> Result<FichaPersonagem, ErroConteudo>;
    /// Ficha pública do item.
    async fn ficha_item(&self, indice: i32) -> Result<FichaItem, ErroConteudo>;
    /// Lista de mapas.
    async fn mapas(&self) -> Result<Vec<Mapa>, ErroConteudo>;
    /// Busca por termo.
    async fn busca(&self, padrao: &str) -> Result<Busca, ErroConteudo>;
    /// Lista de guias.
    async fn guias(&self, categoria: Option<&str>) -> Result<Vec<GuiaResumo>, ErroConteudo>;
    /// Guia por slug.
    async fn guia(&self, slug: &str) -> Result<Guia, ErroConteudo>;
    /// Lista de notícias.
    async fn noticias(&self, limite: i64) -> Result<Vec<NoticiaResumo>, ErroConteudo>;
    /// Notícia por slug.
    async fn noticia(&self, slug: &str) -> Result<Noticia, ErroConteudo>;
    /// Estatísticas do portal.
    async fn estatisticas(&self) -> Result<Estatisticas, ErroConteudo>;
    /// Ranking.
    async fn ranking(&self, limite: i64) -> Result<Vec<Ranking>, ErroConteudo>;
    /// Lançamento atual.
    async fn lancamento(&self) -> Result<Option<Lancamento>, ErroConteudo>;
}
