//! Portas do controle administrativo: fila de comandos e auditoria.
//!
//! A porta não recebe nem devolve o segredo de autenticação; ele fica no caso de uso e na borda.

use crate::dominio::controle::{Auditoria, Comando};

/// Falha ao enfileirar um comando de controle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroFilaControle {
    /// A fila está indisponível (por exemplo, lock envenenado).
    Indisponivel,
}

/// Fila de comandos aceitos e ainda não aplicados ao canal.
pub trait FilaControle: Send + Sync {
    /// Enfileira um comando já validado.
    ///
    /// # Errors
    ///
    /// [`ErroFilaControle::Indisponivel`] quando a fila não aceita o comando.
    fn enfileirar(&self, comando: Comando) -> Result<(), ErroFilaControle>;

    /// Quantos comandos aguardam aplicação.
    fn pendentes(&self) -> usize;

    /// Drena e devolve os comandos aceitos.
    fn drenar(&self) -> Vec<Comando>;
}

/// Registro de auditoria das ações aceitas.
pub trait AuditoriaControle: Send + Sync {
    /// Registra uma ação aceita; a implementação nunca guarda segredo.
    fn registrar(&self, auditoria: Auditoria);

    /// Lista as auditorias acumuladas.
    fn listar(&self) -> Vec<Auditoria>;
}
