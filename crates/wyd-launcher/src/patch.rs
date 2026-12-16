//! Aplicação do patch com rollback (`WYDLCH-F1`, `RF-LCH-003` e `RF-LCH-004`).
//!
//! O caso de uso mora em [`crate::aplicacao::aplicar_atualizacao`] e recebe [`Fonte`] e
//! [`crate::porta::arquivo::Arquivo`] por injeção. Esta fachada mantém a assinatura histórica
//! [`aplicar`] com o adaptador [`ArquivoLocal`]; [`FonteDeDiretorio`] fica reexportada como fonte
//! pronta para pacote local.
//!
//! O crate não baixa nada: a fonte é uma porta implementada pelo chamador — [`FonteDeDiretorio`]
//! cobre o pacote já baixado e os testes, e `http::FonteHttp` cobre o download. O conteúdo do
//! patch é do `wyd-client` (`LCLI-02`); aqui só se aplica o que o manifesto assinado declara.

use std::path::Path;

use crate::adaptador::arquivo::ArquivoLocal;
use crate::modelo::manifesto::Manifest;

pub use crate::adaptador::arquivo::FonteDeDiretorio;
pub use crate::aplicacao::aplicar_atualizacao::PatchError;
pub use crate::modelo::patch::Aplicado;
pub use crate::porta::fonte_http::Fonte;

/// Aplica o manifesto sob `raiz`, lendo os bytes de `fonte` e usando o filesystem local.
///
/// A conferência de todos os arquivos acontece antes da primeira escrita. `Err` garante
/// que a raiz do cliente ficou no estado anterior.
pub fn aplicar(
    manifesto: &Manifest,
    fonte: &mut dyn Fonte,
    raiz: &Path,
) -> Result<Aplicado, PatchError> {
    crate::aplicacao::aplicar_atualizacao::aplicar(manifesto, fonte, &ArquivoLocal, raiz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aplicado_vazio_e_vazio() {
        assert!(Aplicado::default().is_empty());
    }
}
