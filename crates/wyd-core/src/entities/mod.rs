//! ECS mínimo em memória (`RF-CORE-002`, fatia `WYDCORE-F1`).
//!
//! O armazenamento é um `BTreeMap` por [`EntityId`]: a ordem de iteração é a ordem dos
//! identificadores, não a ordem de inserção nem a do `HashMap`. É o que torna o tick
//! reproduzível — dois mundos com as mesmas entidades produzem a mesma sequência de
//! estados, independentemente de plataforma.
//!
//! Componentes desta fatia: posição, deslocamento por tick e vida. Componente novo entra
//! com a página dona (`AGENTS.md` §5, item 1); a estrutura aceita porque é o "ECS mínimo"
//! do roadmap, não um ECS genérico.

use std::collections::BTreeMap;

/// Identificador estável de entidade, atribuído em ordem crescente por [`Mundo::spawn`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(u64);

impl EntityId {
    /// Valor numérico do identificador.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Ponto inteiro no plano da cena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ponto {
    /// Coordenada horizontal.
    pub x: i32,
    /// Coordenada vertical.
    pub y: i32,
}

impl Ponto {
    /// Cria o ponto.
    pub fn novo(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Componentes de uma entidade na primeira fatia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Entidade {
    /// Posição atual.
    pub posicao: Ponto,
    /// Deslocamento aplicado a cada tick.
    pub deslocamento: Ponto,
    /// Vida restante; zero é "sem vida", não remoção automática nesta fatia.
    pub vida: i32,
}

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
        let id = EntityId(self.proximo);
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
