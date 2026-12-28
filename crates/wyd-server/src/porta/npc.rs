//! Porta de leitura do conteúdo de NPCs para a cena do mapa.
//!
//! O servidor pede as definições habilitadas de um mapa e os hashes de todos os templates; o SQL e
//! a conversão de erro ficam no adaptador PostgreSQL (`wyd-db`/`saida::postgres`).

use wyd_core::dominio::combate::HabilidadeDeGolpe;

use crate::dominio::comercio_npc::LinhaDeCatalogo;
use crate::dominio::npc::{ConteudoNpc, ErroNpc};

/// Fonte de conteúdo de NPCs por mapa.
pub trait FonteDeNpcs: Send + Sync {
    /// Lê as definições habilitadas do mapa e os hashes de todos os templates.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroNpc::Fonte`] quando a leitura falha.
    fn npcs_do_mapa(&self, mapa: i16) -> Result<ConteudoNpc, ErroNpc>;

    /// Lê o catálogo de itens habilitados e o override global de preço.
    ///
    /// Dublês sem comércio herdam catálogo vazio.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroNpc::Fonte`] quando a leitura falha.
    fn catalogo_de_loja(&self) -> Result<Vec<LinhaDeCatalogo>, ErroNpc> {
        Ok(Vec::new())
    }

    /// Lê as skills habilitadas de `content.skill_catalog` usadas no ataque.
    ///
    /// Dublês sem combate herdam catálogo vazio.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroNpc::Fonte`] quando a leitura falha.
    fn catalogo_de_habilidades(&self) -> Result<Vec<HabilidadeDeGolpe>, ErroNpc> {
        Ok(Vec::new())
    }
}
