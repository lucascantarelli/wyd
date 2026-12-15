//! Modelo do resultado de aplicação do patch.

/// Resultado de uma aplicação bem-sucedida.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Aplicado {
    /// Caminhos relativos escritos, na ordem do manifesto.
    pub caminhos: Vec<String>,
}

impl Aplicado {
    /// `true` quando o patch não tinha arquivo nenhum.
    pub fn is_empty(&self) -> bool {
        self.caminhos.is_empty()
    }
}
