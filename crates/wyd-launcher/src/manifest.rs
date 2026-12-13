//! Leitura e validação de forma do manifesto (`ADR-LCH-0001`, `LCLI-02`).
//!
//! A validação é de **forma**, não de conteúdo jurídico: o manifesto diz quais arquivos o
//! patch entrega, com tamanho e `sha256`; se um caminho escapa da raiz, se dois caminhos
//! repetem ou se um hash não é SHA-256, o manifesto é recusado antes de tocar no disco.

use std::collections::HashSet;

use serde::Deserialize;

/// Versão do formato aceita por este crate. Valor novo exige código novo, não fallback.
pub const SCHEMA: u32 = 1;

/// Canais de publicação registrados em `portal.launcher_release.channel`.
const CHANNELS: [&str; 2] = ["stable", "beta"];

/// Manifesto do patch, como declarado no `ADR-LCH-0001`.
///
/// Campo desconhecido reprova: o schema publicado
/// (`planejamento-0.1.0/wyd-launcher/docs/specs/manifest.schema.json`) também fecha o objeto, e os
/// dois não podem divergir.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Versão do schema do manifesto; só `SCHEMA` é aceita.
    pub schema: u32,
    /// Canal de publicação; só `stable` e `beta`.
    pub channel: String,
    /// Versão do patch em semver `MAJOR.MINOR.PATCH`.
    pub version: String,
    /// SHA-256 do executável do cliente que este patch atende.
    pub client_build: String,
    /// Versão mínima que pode receber o patch.
    pub min_version: String,
    /// Arquivos do patch, comparados por `sha256` antes da aplicação.
    #[serde(default)]
    pub files: Vec<FileEntry>,
    /// Identificador da chave que assinou o manifesto (rotação sem migration).
    /// Ausente em manifests legados ou não assinados.
    #[serde(default)]
    pub key_id: Option<String>,
    /// Data/hora de publicação (informativo, não validado).
    #[serde(default)]
    pub published_at: Option<String>,
}

/// Um arquivo entregue pelo patch.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileEntry {
    /// Caminho relativo à raiz do cliente, com `/` como separador.
    pub path: String,
    /// Tamanho do arquivo em bytes.
    pub size: u64,
    /// SHA-256 em 64 dígitos hexadecimais minúsculos.
    pub sha256: String,
    /// Onde o arquivo é servido. Ausente enquanto não há host de release (`P`).
    #[serde(default)]
    pub url: Option<String>,
}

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

/// Falha de forma do manifesto — sempre anterior a qualquer leitura de arquivo.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    /// JSON malformado na leitura do manifesto.
    #[error("JSON inválido: {0}")]
    Json(String),
    /// Schema diferente do suportado.
    #[error("schema {0} não suportado (esperado {SCHEMA})")]
    Schema(u32),
    /// Canal fora de `stable`/`beta`.
    #[error("canal desconhecido: {0}")]
    Channel(String),
    /// Campo obrigatório vazio.
    #[error("campo vazio: {0}")]
    Empty(&'static str),
    /// Versão que não segue semver `MAJOR.MINOR.PATCH`.
    #[error("`{campo}` não é semver MAJOR.MINOR.PATCH: {valor}")]
    Semver {
        /// Nome do campo com a versão inválida.
        campo: &'static str,
        /// Valor recebido.
        valor: String,
    },
    /// `client_build` que não é SHA-256 de 64 hex.
    #[error("`client_build` não é SHA-256: {0}")]
    ClientBuild(String),
    /// Manifesto sem nenhum arquivo.
    #[error("manifesto sem arquivos")]
    NoFiles,
    /// Caminho relativo inválido ou que escapa da raiz.
    #[error("caminho inválido no manifesto: {0}")]
    Path(String),
    /// Dois arquivos declaram o mesmo caminho.
    #[error("caminho repetido no manifesto: {0}")]
    DuplicatePath(String),
    /// `sha256` que não é 64 hex minúsculos.
    #[error("`sha256` inválido para {path}: esperado 64 hex minúsculos")]
    Sha256 {
        /// Caminho do arquivo com hash inválido.
        path: String,
    },
    /// `url` que não usa https.
    #[error("`url` não é https para {0}")]
    Url(String),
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

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "26a6140b9a31258b018e17c53ca47df17c532e3ae362d73ba6c764d38686a81f";

    fn manifesto(files: &str) -> String {
        format!(
            r#"{{"schema":1,"channel":"stable","version":"1.0.0","client_build":"{HASH}","min_version":"1.0.0","files":[{files}]}}"#
        )
    }

    fn arquivo(path: &str, sha256: &str) -> String {
        // O caminho entra escapado: uma barra invertida literal no JSON é `\\`, não `\`.
        let path = serde_json::to_string(path).expect("escapar caminho");
        format!(r#"{{"path":{path},"size":1,"sha256":"{sha256}"}}"#)
    }

    #[test]
    fn aceita_manifesto_valido() {
        let texto = manifesto(&arquivo("client/UI/strdef.bin", HASH));
        let lido = Manifest::from_json(&texto).expect("manifesto válido");
        assert_eq!(lido.files.len(), 1);
    }

    #[test]
    fn recusa_schema_desconhecido() {
        let texto = manifesto(&arquivo("a.bin", HASH)).replace("\"schema\":1", "\"schema\":2");
        assert_eq!(Manifest::from_json(&texto), Err(ManifestError::Schema(2)));
    }

    #[test]
    fn recusa_caminho_que_escapa_da_raiz() {
        for caminho in [
            "../fora.bin",
            "/absoluto.bin",
            "C:/windows.bin",
            "a\\b.bin",
            "a//b.bin",
        ] {
            let texto = manifesto(&arquivo(caminho, HASH));
            assert!(
                matches!(Manifest::from_json(&texto), Err(ManifestError::Path(_))),
                "aceitou {caminho}"
            );
        }
    }

    #[test]
    fn recusa_caminho_repetido() {
        let texto = manifesto(&format!(
            "{},{}",
            arquivo("a.bin", HASH),
            arquivo("a.bin", HASH)
        ));
        assert_eq!(
            Manifest::from_json(&texto),
            Err(ManifestError::DuplicatePath("a.bin".to_string()))
        );
    }

    #[test]
    fn recusa_hash_fora_do_formato() {
        for hash in ["abc", &HASH.to_uppercase(), &HASH[..63]] {
            let texto = manifesto(&arquivo("a.bin", hash));
            assert!(
                matches!(
                    Manifest::from_json(&texto),
                    Err(ManifestError::Sha256 { .. })
                ),
                "aceitou {hash}"
            );
        }
    }

    #[test]
    fn recusa_manifesto_sem_arquivos() {
        assert_eq!(
            Manifest::from_json(&manifesto("")),
            Err(ManifestError::NoFiles)
        );
    }

    #[test]
    fn recusa_url_que_nao_e_https() {
        let texto = manifesto(&format!(
            r#"{{"path":"a.bin","size":1,"sha256":"{HASH}","url":"http://x"}}"#
        ));
        assert!(matches!(
            Manifest::from_json(&texto),
            Err(ManifestError::Url(_))
        ));
    }

    #[test]
    fn recusa_versao_fora_do_semver() {
        for versao in ["1.0", "1.0.0.0", "v1.0.0", "1.0.x"] {
            let texto = manifesto(&arquivo("a.bin", HASH)).replace(
                "\"version\":\"1.0.0\"",
                &format!("\"version\":\"{versao}\""),
            );
            assert!(
                matches!(
                    Manifest::from_json(&texto),
                    Err(ManifestError::Semver {
                        campo: "version",
                        ..
                    })
                ),
                "aceitou {versao}"
            );
        }
    }

    #[test]
    fn recusa_campo_desconhecido() {
        let texto = manifesto(&arquivo("a.bin", HASH))
            .replace("{\"schema\":1", "{\"extra\":1,\"schema\":1");
        assert!(matches!(
            Manifest::from_json(&texto),
            Err(ManifestError::Json(_))
        ));
        let arquivo_com_extra =
            format!(r#"{{"path":"a.bin","size":1,"sha256":"{HASH}","extra":true}}"#);
        assert!(matches!(
            Manifest::from_json(&manifesto(&arquivo_com_extra)),
            Err(ManifestError::Json(_))
        ));
    }

    #[test]
    fn reconhece_semver() {
        assert!(is_semver("1.0.0"));
        assert!(is_semver("10.20.30"));
        assert!(!is_semver("1.0"));
        assert!(!is_semver("1.0.0-rc1"));
    }

    #[test]
    fn reconhece_sha256_canonico() {
        assert!(is_sha256(HASH));
        assert!(!is_sha256(&HASH.to_uppercase()));
        assert!(!is_sha256(""));
    }
}
