//! CMS do portal (`G2`) sobre o `wyd-db`.
//!
//! Notícia, guia e release: as três leituras de trabalho da equipe e as três escritas de estado.

use super::portal_comum::com_prazo;
use super::Banco;
use crate::dominio::portal::erro::ErroPortal;
use serde_json::Value;
use wyd_db::porta::portal::cms;

impl Banco {
    /// Todas as notícias, das mais recentes para as mais antigas.
    pub(crate) async fn portal_noticias(&self) -> Result<Value, ErroPortal> {
        com_prazo(cms::listar_noticias(self.pool().inner())).await
    }

    /// Publica ou volta a notícia para rascunho.
    pub(crate) async fn portal_publicar_noticia(
        &self,
        id: i64,
        publicar: bool,
    ) -> Result<Option<Value>, ErroPortal> {
        com_prazo(cms::publicar_noticia(self.pool().inner(), id, publicar)).await
    }

    /// Todos os guias.
    pub(crate) async fn portal_guias(&self) -> Result<Value, ErroPortal> {
        com_prazo(cms::listar_guias(self.pool().inner())).await
    }

    /// Publica ou volta o guia para rascunho.
    pub(crate) async fn portal_publicar_guia(
        &self,
        id: i64,
        publicar: bool,
    ) -> Result<Option<Value>, ErroPortal> {
        com_prazo(cms::publicar_guia(self.pool().inner(), id, publicar)).await
    }

    /// Releases do launcher, das mais recentes para as mais antigas.
    pub(crate) async fn portal_lancamentos(&self) -> Result<Value, ErroPortal> {
        com_prazo(cms::listar_releases(self.pool().inner())).await
    }

    /// Publica a release e revoga a anterior do mesmo canal.
    pub(crate) async fn portal_publicar_lancamento(
        &self,
        channel: &str,
        version: &str,
        manifest_url: &str,
        manifest_sha256: &str,
        notes_md: &str,
        person_id: i64,
    ) -> Result<Value, ErroPortal> {
        com_prazo(cms::publicar_release(
            self.pool().inner(),
            channel,
            version,
            manifest_url,
            manifest_sha256,
            notes_md,
            person_id,
        ))
        .await
    }
}
