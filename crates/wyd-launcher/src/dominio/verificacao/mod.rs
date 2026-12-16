//! Regras puras de manifesto e verificação (`ADR-LCH-0001`, `LCLI-02`).
//!
//! A validação é de **forma**, não de conteúdo jurídico: o manifesto diz quais arquivos o
//! patch entrega, com tamanho e `sha256`; se um caminho escapa da raiz, se dois caminhos
//! repetem ou se um hash não é SHA-256, o manifesto é recusado antes de tocar no disco.
//!
//! A comparação com bytes medidos também é pura: [`conferir_bytes`] e [`conferir_medicao`]
//! classificam divergência sem abrir arquivo. A leitura do disco fica no adaptador, injetado pela
//! fachada [`mod@crate::verify`].

mod erro;
mod manifesto;
mod medicao;
#[cfg(test)]
mod tests;

pub use erro::ManifestError;
pub use manifesto::{is_semver, is_sha256};
pub use medicao::{conferir_bytes, conferir_medicao, Divergence, Report};
