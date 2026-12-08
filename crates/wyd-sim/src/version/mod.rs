//! Versões que tornam um resultado reproduzível (`LSIM-02`).
//!
//! `formula_version` identifica a implementação da fórmula; `content_version` identifica o
//! catálogo usado. Um relatório sem as duas não é citável.

/// Versão do conjunto de fórmulas que o cenário exercita.
///
/// Mudança de código que altere o resultado de qualquer fórmula do cenário incrementa este
/// número; mudança de conteúdo não (`LSIM-02`). A versão de cada fórmula isolada vive no
/// módulo dela (`damage::FORMULA_VERSION`, `accuracy::FORMULA_VERSION`, `drop::FORMULA_VERSION`).
pub const FORMULA_VERSION: u32 = 1;

/// Número de `content.content_version.version` usado no cálculo (`LSIM-02`): é o inteiro da
/// linha única, não o `id` nem o nome do build. A série sela a versão em 7 (`0027`).
pub const CONTENT_VERSION: u32 = 7;

/// Par de versões que acompanha todo relatório.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Versoes {
    /// Implementação da fórmula.
    pub formula: u32,
    /// Catálogo de conteúdo.
    pub content: u32,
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
            "formula_version=1;content_version=7"
        );
    }
}
