//! Adaptador de processo local para a porta [`crate::porta::processo::Processo`].
//!
//! Usa `std::process::Command` sem shell; os argumentos entram um a um e o diretório de trabalho
//! é a pasta do jogo, que é o contrato observado pelo cliente.

use std::io;
use std::path::Path;
use std::process::Command;

use crate::porta::processo::Processo;

/// Inicia um processo local com diretório de trabalho próprio.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessoLocal;

impl Processo for ProcessoLocal {
    fn iniciar(&self, programa: &Path, argumentos: &[String], diretorio: &Path) -> io::Result<u32> {
        let filho = Command::new(programa)
            .args(argumentos)
            .current_dir(diretorio)
            .spawn()?;
        Ok(filho.id())
    }
}
