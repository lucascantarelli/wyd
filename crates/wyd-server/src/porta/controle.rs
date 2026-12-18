//! Portas do controle administrativo: fila, auditoria e sessões controláveis.
//!
//! A porta não recebe nem devolve o segredo de autenticação; ele fica no caso de uso e na borda.

use std::time::Duration;

use crate::dominio::controle::{Auditoria, Comando, EscopoBroadcast};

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

    /// Aguarda até `prazo` por comandos e devolve o que houver para aplicar.
    fn aguardar(&self, prazo: Duration) -> Vec<Comando>;
}

/// Capacidades do canal para aplicar comandos às sessões abertas.
pub trait SessoesDeControle: Send + Sync {
    /// Encerra a sessão alvo; `true` quando ela estava aberta neste processo.
    fn expulsar(&self, session_id: u64) -> bool;

    /// Entrega a mensagem de painel às sessões alcançadas; devolve quantas receberam.
    fn transmitir(&self, escopo: EscopoBroadcast, mensagem: &str) -> usize;
}

/// Registro de auditoria das ações aceitas.
pub trait AuditoriaControle: Send + Sync {
    /// Registra uma ação aceita; a implementação nunca guarda segredo.
    fn registrar(&self, auditoria: Auditoria);

    /// Lista as auditorias acumuladas.
    fn listar(&self) -> Vec<Auditoria>;
}
