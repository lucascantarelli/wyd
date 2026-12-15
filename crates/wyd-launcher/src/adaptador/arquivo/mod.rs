//! Adaptador de arquivo local (`std::fs`) para a porta [`crate::porta::arquivo::Arquivo`].

use std::fs;
use std::io;
use std::path::Path;

use crate::porta::arquivo::Arquivo;

mod fonte_diretorio;
pub use fonte_diretorio::FonteDeDiretorio;

/// Implementação da porta de arquivo sobre o filesystem do sistema.
#[derive(Debug, Default, Clone, Copy)]
pub struct ArquivoLocal;

impl Arquivo for ArquivoLocal {
    fn ler(&self, caminho: &Path) -> io::Result<Option<Vec<u8>>> {
        match fs::read(caminho) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(erro) if erro.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(erro) => Err(erro),
        }
    }

    fn escrever(&self, caminho: &Path, bytes: &[u8]) -> io::Result<()> {
        fs::write(caminho, bytes)
    }

    fn criar_diretorios(&self, caminho: &Path) -> io::Result<()> {
        fs::create_dir_all(caminho)
    }

    fn renomear(&self, origem: &Path, destino: &Path) -> io::Result<()> {
        fs::rename(origem, destino)
    }

    fn substituir(&self, origem: &Path, destino: &Path) -> io::Result<()> {
        match fs::rename(origem, destino) {
            Ok(()) => Ok(()),
            Err(primeiro) => {
                // No Windows o rename falha se o destino existe; remover e repetir é o
                // único caminho sem API específica de plataforma. O conteúdo já está no
                // `.tmp` e no `.bak`, então a janela sem arquivo é de microssegundos.
                match fs::remove_file(destino) {
                    Ok(()) => fs::rename(origem, destino),
                    Err(_) => Err(primeiro),
                }
            }
        }
    }

    fn remover(&self, caminho: &Path) -> io::Result<()> {
        fs::remove_file(caminho)
    }

    fn existe(&self, caminho: &Path) -> bool {
        caminho.exists()
    }

    fn eh_arquivo(&self, caminho: &Path) -> bool {
        caminho.is_file()
    }
}
