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

/// Falha de uma entidade durante o checkpoint de persistência.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FalhaDePersistencia {
    /// Entidade que não foi gravada.
    pub entidade: EntityId,
    /// Erro tipado devolvido pela porta.
    pub motivo: ErroPersistencia,
}

/// Porta de persistência de entidades do core.
///
/// O checkpoint do release grava cada entidade por esta porta; leitura fica com o adaptador
/// concreto que precisar consultar o que foi gravado.
pub trait PortaDePersistencia {
    /// Salva a entidade pelo identificador; salvar o mesmo id substitui o valor anterior.
    fn salvar(&mut self, id: EntityId, entidade: Entidade) -> Result<(), ErroPersistencia>;
}
