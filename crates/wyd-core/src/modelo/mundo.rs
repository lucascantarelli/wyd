//! Mundo em memória com ordem determinística de iteração (`C2`).

use std::collections::BTreeMap;

use crate::modelo::atributos::Entidade;
use crate::modelo::id::EntityId;

/// Mundo em memória, com ordem determinística de iteração.
#[derive(Debug, Default, Clone)]
pub struct Mundo {
    proximo: u64,
    entidades: BTreeMap<EntityId, Entidade>,
}

impl Mundo {
    /// Mundo vazio.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insere uma entidade e devolve o identificador atribuído.
    pub fn spawn(&mut self, entidade: Entidade) -> EntityId {
        self.proximo += 1;
        let id = EntityId::novo(self.proximo);
        self.entidades.insert(id, entidade);
        id
    }

    /// Remove a entidade; `false` quando o identificador não existe.
    pub fn despawn(&mut self, id: EntityId) -> bool {
        self.entidades.remove(&id).is_some()
    }

    /// Entidade pelo identificador.
    pub fn get(&self, id: EntityId) -> Option<&Entidade> {
        self.entidades.get(&id)
    }

    /// Entidade mutável pelo identificador.
    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entidade> {
        self.entidades.get_mut(&id)
    }

    /// Quantidade de entidades.
    pub fn len(&self) -> usize {
        self.entidades.len()
    }

    /// `true` quando não há entidade.
    pub fn is_empty(&self) -> bool {
        self.entidades.is_empty()
    }

    /// Iteração determinística por identificador.
    pub fn iter(&self) -> impl Iterator<Item = (EntityId, &Entidade)> {
        self.entidades.iter().map(|(id, entidade)| (*id, entidade))
    }

    /// Identificadores na ordem do tick.
    pub fn ids(&self) -> Vec<EntityId> {
        self.entidades.keys().copied().collect()
    }

    /// Resumo textual do estado, determinístico para o mesmo conteúdo.
    ///
    /// Serve ao teste de regressão: o mesmo mundo produz exatamente a mesma string.
    pub fn resumo(&self) -> String {
        let mut saida = String::new();
        for (id, entidade) in self.iter() {
            saida.push_str(&format!(
                "{}:{},{}:{},{};",
                id.get(),
                entidade.posicao.x,
                entidade.posicao.y,
                entidade.deslocamento.x,
                entidade.deslocamento.y
            ));
        }
        saida
    }
}
