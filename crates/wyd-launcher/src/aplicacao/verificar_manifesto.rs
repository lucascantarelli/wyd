//! Caso de uso de verificação do manifesto contra a porta de arquivo.
//!
//! Não abre arquivo diretamente: recebe [`Arquivo`] e classifica cada divergência pelo domínio
//! ([`crate::dominio::verificacao::conferir_bytes`]).

use std::io;
use std::path::Path;

use crate::dominio::verificacao::{conferir_bytes, Report};
use crate::modelo::manifesto::Manifest;
use crate::porta::arquivo::Arquivo;

/// Verifica cada arquivo do manifesto sob `raiz`, sem escrever nada.
pub fn verificar(manifest: &Manifest, arquivo: &dyn Arquivo, raiz: &Path) -> io::Result<Report> {
    let mut report = Report::default();
    for item in &manifest.files {
        let caminho = raiz.join(&item.path);
        report.checked += 1;
        let bytes = arquivo.ler(&caminho)?;
        if let Some(divergencia) = conferir_bytes(item, bytes.as_deref()) {
            report.divergences.push(divergencia);
        }
    }
    Ok(report)
}
