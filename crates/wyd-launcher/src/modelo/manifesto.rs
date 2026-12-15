//! Modelo do manifesto do patch (`ADR-LCH-0001`, `LCLI-02`) — tipos puros.
//!
//! A validação de forma vive em [`crate::dominio::verificacao`]. Campo desconhecido reprova na
//! desserialização: o schema publicado
//! (`planejamento-0.1.0/wyd-launcher/docs/specs/manifest.schema.json`) também fecha o objeto, e os
//! dois não podem divergir.

use serde::Deserialize;

/// Versão do formato aceita por este crate. Valor novo exige código novo, não fallback.
pub const SCHEMA: u32 = 1;

/// Canais de publicação registrados em `portal.launcher_release.channel`.
pub(crate) const CHANNELS: [&str; 2] = ["stable", "beta"];

/// Manifesto do patch, como declarado no `ADR-LCH-0001`.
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
