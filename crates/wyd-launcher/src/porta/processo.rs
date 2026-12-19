//! Porta de processo — a aplicação planeja e abre o cliente sem chamar `std::process`.

use std::io;
use std::path::Path;

/// Inicia um processo com diretório de trabalho próprio.
pub trait Processo {
    /// Cria o processo e devolve o PID; argumentos não passam por shell.
    ///
    /// O processo criado é independente do launcher: continua depois que ele fecha, mas o adaptador
    /// local não deixa o filho como zumbi nem o mantém preso aos descritores padrão do launcher.
    fn iniciar(&self, programa: &Path, argumentos: &[String], diretorio: &Path) -> io::Result<u32>;
}
