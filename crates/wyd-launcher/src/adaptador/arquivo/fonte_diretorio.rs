//! Fonte de diretório para a porta [`crate::porta::fonte_http::Fonte`].
//!
//! Lê `raiz/<path>` do pacote já baixado ou de uma fixture de teste, sem rede.

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::modelo::manifesto::FileEntry;
use crate::porta::fonte_http::Fonte;

/// Fonte que lê `raiz/<path>` de um diretório — pacote baixado ou fixture de teste.
#[derive(Debug, Clone)]
pub struct FonteDeDiretorio {
    raiz: PathBuf,
}

impl FonteDeDiretorio {
    /// Cria a fonte apontando para `raiz`.
    pub fn new(raiz: impl Into<PathBuf>) -> Self {
        Self { raiz: raiz.into() }
    }
}

impl Fonte for FonteDeDiretorio {
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>> {
        fs::read(self.raiz.join(&arquivo.path))
    }
}
