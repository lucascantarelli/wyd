//! Porta de processo — a aplicação planeja e abre o cliente sem chamar `std::process`.

use std::io;
use std::path::Path;

/// Inicia um processo com diretório de trabalho próprio.
pub trait Processo {
    /// Cria o processo e devolve o PID; argumentos não passam por shell.
    fn iniciar(&self, programa: &Path, argumentos: &[String], diretorio: &Path) -> io::Result<u32>;
}
