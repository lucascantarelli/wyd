//! Catálogo de habilidades de golpe compartilhado pelas sessões do canal.
//!
//! O boot define o catálogo uma única vez (`OnceLock`); a cena consulta pelo
//! `SkillIndex` do pacote. Sem catálogo, o corpo a corpo continua funcionando e
//! skills são recusadas por ausência.

use wyd_core::dominio::combate::{CatalogoDeHabilidades, HabilidadeDeGolpe};

use super::SessoesDoCanal;

impl SessoesDoCanal {
    /// Fixa o catálogo carregado do banco no boot; chamadas posteriores são
    /// ignoradas (o conteúdo é imutável durante a execução).
    pub fn definir_habilidades(&self, catalogo: CatalogoDeHabilidades) {
        let _ = self.habilidades.set(catalogo);
    }

    /// Habilidade pelo índice do fio; `None` quando o catálogo não foi definido
    /// ou o índice não existe.
    pub(crate) fn habilidade(&self, indice: i16) -> Option<HabilidadeDeGolpe> {
        self.habilidades.get()?.obter(indice)
    }
}
