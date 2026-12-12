//! Adaptador da porta de leitura sobre o SQL que já mora em `conteudo`.

use super::Banco;
use crate::aplicacao::porta::leitura::Leitura;
use async_trait::async_trait;

#[async_trait]
impl Leitura for Banco {
    async fn ficha_personagem(
        &self,
        id: &str,
    ) -> Result<
        crate::adaptadores::entrada::http::conteudo::dto::detalhe::FichaPersonagem,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::ficha_personagem(self, id).await
    }
    async fn ficha_item(
        &self,
        indice: i32,
    ) -> Result<
        crate::adaptadores::entrada::http::conteudo::dto::detalhe::FichaItem,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::ficha_item(self, indice).await
    }
    async fn mapas(
        &self,
    ) -> Result<
        Vec<crate::adaptadores::entrada::http::conteudo::dto::detalhe::Mapa>,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::mapas(self).await
    }
    async fn busca(
        &self,
        padrao: &str,
    ) -> Result<
        crate::adaptadores::entrada::http::conteudo::dto::detalhe::Busca,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::busca(self, padrao).await
    }
    async fn guias(
        &self,
        categoria: Option<&str>,
    ) -> Result<
        Vec<crate::adaptadores::entrada::http::conteudo::dto::GuiaResumo>,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::guias(self, categoria).await
    }
    async fn guia(
        &self,
        slug: &str,
    ) -> Result<
        crate::adaptadores::entrada::http::conteudo::dto::Guia,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::guia(self, slug).await
    }
    async fn noticias(
        &self,
        limite: i64,
    ) -> Result<
        Vec<crate::adaptadores::entrada::http::conteudo::dto::NoticiaResumo>,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::noticias(self, limite).await
    }
    async fn noticia(
        &self,
        slug: &str,
    ) -> Result<
        crate::adaptadores::entrada::http::conteudo::dto::Noticia,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::noticia(self, slug).await
    }
    async fn estatisticas(
        &self,
    ) -> Result<
        crate::adaptadores::entrada::http::conteudo::dto::Estatisticas,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::estatisticas(self).await
    }
    async fn ranking(
        &self,
        limite: i64,
    ) -> Result<
        Vec<crate::adaptadores::entrada::http::conteudo::dto::Ranking>,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::ranking(self, limite).await
    }
    async fn lancamento(
        &self,
    ) -> Result<
        Option<crate::adaptadores::entrada::http::conteudo::dto::Lancamento>,
        crate::dominio::conteudo::erro::ErroConteudo,
    > {
        Banco::lancamento(self).await
    }
}
