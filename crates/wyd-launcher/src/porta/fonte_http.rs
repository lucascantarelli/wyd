//! Porta de aquisição dos arquivos do patch.
//!
//! O launcher real baixa por HTTPS (`crate::http::FonteHttp`); o teste lê de diretório ou de um
//! dublê. A aplicação recebe esta porta e não conhece `reqwest`.

use std::io;

use crate::modelo::manifesto::FileEntry;

/// De onde vêm os bytes do patch.
pub trait Fonte {
    /// Lê os bytes do arquivo declarado, ou devolve o erro de I/O da fonte.
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>>;
}
