//! Termo de busca e padrão `LIKE` do recurso `/search`.
//!
//! Regra pura: o termo é aparado e limitado; o padrão escapa `%` e `_`.

use crate::adaptadores::entrada::http::requisicao::Parametros;

/// Lê `q` da busca, já decodificado.
pub fn termo(consulta: &str) -> String {
    Parametros::de(consulta).valor("q").unwrap_or_default()
}

/// Padrão `LIKE` do termo, com `\`, `%` e `_` escapados.
pub fn padrao_like(termo: &str) -> String {
    let mut padrao = String::with_capacity(termo.len() + 2);
    padrao.push('%');
    for caractere in termo.trim().chars() {
        if matches!(caractere, '\\' | '%' | '_') {
            padrao.push('\\');
        }
        padrao.push(caractere);
    }
    padrao.push('%');
    padrao
}
