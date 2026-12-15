//! Porta de persistência de entidades (`C0`).
//!
//! O core não conhece SQL, driver nem tabela. Um adaptador de produção traduz esta porta
//! para o contrato do `wyd-db`; o adaptador de memória existe para testes e para a fila.

use crate::modelo::atributos::Entidade;
use crate::modelo::id::EntityId;

/// Falha da porta de persistência, sem detalhes de driver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroPersistencia {
    /// Repositório indisponível ou fora de alcance.
    Indisponivel(String),
    /// Operação recusada por estado inválido.
    Invalida(String),
}

/// Porta de persistência de entidades do core.
pub trait PortaDePersistencia {
    /// Salva a entidade pelo identificador; salvar o mesmo id substitui o valor anterior.
    fn salvar(&mut self, id: EntityId, entidade: Entidade) -> Result<(), ErroPersistencia>;

    /// Carrega a entidade pelo identificador; ausência é `Ok(None)`.
    fn carregar(&self, id: EntityId) -> Result<Option<Entidade>, ErroPersistencia>;
}
