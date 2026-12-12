//! Formato da chave de idempotência do contrato C4.
//!
//! Regra pura: `16–64` caracteres `[A-Za-z0-9_-]`, sem I/O.

/// Tamanho mínimo da `Idempotency-Key`, em caracteres.
pub const CHAVE_MIN: usize = 16;

/// Tamanho máximo da `Idempotency-Key`, em caracteres.
pub const CHAVE_MAX: usize = 64;

/// Verdadeiro quando `chave` tem `16–64` caracteres `[A-Za-z0-9_-]`.
pub fn chave_valida(chave: &str) -> bool {
    let n = chave.chars().count();
    (CHAVE_MIN..=CHAVE_MAX).contains(&n)
        && chave
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Chave da ação gravada, lida do caminho `GET /actions/{key}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChaveAcao(String);

impl ChaveAcao {
    /// Aceita segmento não vazio, sem `/`; o formato é conferido na consulta.
    #[must_use]
    pub fn do_caminho(segmento: &str) -> Option<Self> {
        (!segmento.is_empty() && !segmento.contains('/')).then(|| Self(segmento.to_string()))
    }

    /// Valor cru, para a consulta no banco e no registro em memória.
    #[must_use]
    pub fn valor(&self) -> &str {
        &self.0
    }

    /// Verdadeiro quando o segmento tem o formato de `Idempotency-Key`.
    #[must_use]
    pub fn valida(&self) -> bool {
        chave_valida(&self.0)
    }
}

/// Alias em inglês para [`chave_valida`].
pub fn validar_chave(chave: &str) -> bool {
    chave_valida(chave)
}

/// Alias em inglês para [`chave_valida`].
pub fn key_valida(chave: &str) -> bool {
    chave_valida(chave)
}
