//! Verificação do manifesto contra o disco (`LCLI-02`) — fachada do caso de uso com adaptador local.
//!
//! O caso de uso mora em [`crate::aplicacao::verificar_manifesto`] e recebe a porta
//! [`crate::porta::arquivo::Arquivo`]. Esta fachada mantém a assinatura histórica
//! [`verify`] injetando o adaptador [`ArquivoLocal`].

use std::io;
use std::path::Path;

use crate::adaptador::arquivo::ArquivoLocal;
use crate::modelo::manifesto::Manifest;

pub use crate::dominio::integridade::sha256_hex;
pub use crate::dominio::verificacao::{conferir_medicao, Divergence, Report};

/// Verifica cada arquivo do manifesto sob `root`, sem escrever nada.
pub fn verify(manifest: &Manifest, root: &Path) -> io::Result<Report> {
    crate::aplicacao::verificar_manifesto::verificar(manifest, &ArquivoLocal, root)
}
