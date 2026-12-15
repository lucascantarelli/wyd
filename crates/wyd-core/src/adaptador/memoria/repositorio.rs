//! Repositório de entidades em memória (`C0`).
//!
//! O mapa usa `BTreeMap` por [`EntityId`] para manter iteração determinística. Não há
//! SQL, driver nem conexão: é o adaptador de teste da porta de persistência.

use std::collections::BTreeMap;

use crate::modelo::atributos::Entidade;
use crate::modelo::id::EntityId;
use crate::porta::persistencia::{ErroPersistencia, PortaDePersistencia};

/// Repositório determinístico de entidades em memória.
#[derive(Debug, Default)]
pub struct RepositorioEmMemoria {
    registros: BTreeMap<EntityId, Entidade>,
}

impl RepositorioEmMemoria {
    /// Repositório vazio.
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }
}

impl PortaDePersistencia for RepositorioEmMemoria {
    fn salvar(&mut self, id: EntityId, entidade: Entidade) -> Result<(), ErroPersistencia> {
        self.registros.insert(id, entidade);
        Ok(())
    }

    fn carregar(&self, id: EntityId) -> Result<Option<Entidade>, ErroPersistencia> {
        Ok(self.registros.get(&id).copied())
    }
}
