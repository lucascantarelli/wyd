use std::collections::HashSet;

use super::erro::ManifestError;
use crate::modelo::manifesto::{Manifest, CHANNELS, SCHEMA};

impl Manifest {
    /// Lê e valida o manifesto. Não toca no disco.
    pub fn from_json(texto: &str) -> Result<Self, ManifestError> {
        let manifesto: Self =
            serde_json::from_str(texto).map_err(|erro| ManifestError::Json(erro.to_string()))?;
        manifesto.validate()?;
        Ok(manifesto)
    }

    /// Valida a forma do manifesto já desserializado.
    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.schema != SCHEMA {
            return Err(ManifestError::Schema(self.schema));
        }
        if !CHANNELS.contains(&self.channel.as_str()) {
            return Err(ManifestError::Channel(self.channel.clone()));
        }
        require_non_empty(&self.version, "version")?;
        require_non_empty(&self.min_version, "min_version")?;
        if !is_semver(&self.version) {
            return Err(ManifestError::Semver {
                campo: "version",
                valor: self.version.clone(),
            });
        }
        if !is_semver(&self.min_version) {
            return Err(ManifestError::Semver {
                campo: "min_version",
                valor: self.min_version.clone(),
            });
        }
        if !is_sha256(&self.client_build) {
            return Err(ManifestError::ClientBuild(self.client_build.clone()));
        }
        if self.files.is_empty() {
            return Err(ManifestError::NoFiles);
        }

        let mut vistos: HashSet<&str> = HashSet::new();
        for arquivo in &self.files {
            if !is_relative_path(&arquivo.path) {
                return Err(ManifestError::Path(arquivo.path.clone()));
            }
            if !vistos.insert(arquivo.path.as_str()) {
                return Err(ManifestError::DuplicatePath(arquivo.path.clone()));
            }
            if !is_sha256(&arquivo.sha256) {
                return Err(ManifestError::Sha256 {
                    path: arquivo.path.clone(),
                });
            }
            if let Some(url) = &arquivo.url {
                if !url.starts_with("https://") {
                    return Err(ManifestError::Url(arquivo.path.clone()));
                }
            }
        }
        Ok(())
    }
}

fn require_non_empty(valor: &str, campo: &'static str) -> Result<(), ManifestError> {
    if valor.trim().is_empty() {
        return Err(ManifestError::Empty(campo));
    }
    Ok(())
}

/// `true` para `MAJOR.MINOR.PATCH`, só dígitos (sem pré-release nem build).
pub fn is_semver(valor: &str) -> bool {
    let partes: Vec<&str> = valor.split('.').collect();
    partes.len() == 3
        && partes
            .iter()
            .all(|parte| !parte.is_empty() && parte.bytes().all(|b| b.is_ascii_digit()))
}

/// `true` para 64 dígitos hexadecimais minúsculos.
pub fn is_sha256(valor: &str) -> bool {
    valor.len() == 64
        && valor
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// `true` para caminho relativo com `/`, sem `..`, raiz absoluta, letra de unidade ou `\`.
fn is_relative_path(caminho: &str) -> bool {
    if caminho.is_empty() || caminho.starts_with('/') || caminho.contains('\\') {
        return false;
    }
    if caminho.contains(':') {
        return false;
    }
    caminho
        .split('/')
        .all(|parte| !parte.is_empty() && parte != "." && parte != "..")
}
