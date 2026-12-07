//! Versões que tornam um resultado reproduzível (`LSIM-02`).
//!
//! `formula_version` identifica a implementação da fórmula; `content_version` identifica o
//! catálogo usado. Um relatório sem as duas não é citável.

/// Versão da implementação das fórmulas desta árvore.
pub const FORMULA_VERSION: &str = "0.1.0";

/// Versão do conteúdo usada quando o chamador não fornece catálogo.
pub const CONTENT_VERSION: &str = "7662";

/// Par de versões que acompanha todo relatório.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Versoes {
    /// Implementação da fórmula.
    pub formula: &'static str,
    /// Catálogo de conteúdo.
    pub content: &'static str,
}

impl Default for Versoes {
    fn default() -> Self {
        Self {
            formula: FORMULA_VERSION,
            content: CONTENT_VERSION,
        }
    }
}

impl Versoes {
    /// Cabeçalho determinístico do relatório.
    #[must_use]
    pub fn cabecalho(self) -> String {
        format!(
            "formula_version={};content_version={}",
            self.formula, self.content
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabecalho_declara_as_duas_versoes() {
        assert_eq!(
            Versoes::default().cabecalho(),
            "formula_version=0.1.0;content_version=7662"
        );
    }
}
