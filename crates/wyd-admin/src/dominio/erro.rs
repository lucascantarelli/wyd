//! Envelope de erro do contrato C4 (§3): `{"error": {"code": "ADM_…", "trace_id": "…"}}`.
//!
//! Cada assunto tem o próprio enum de erro — escrita distingue `409` de `422`, leitura não — e
//! todos expõem a mesma dupla status/código. Esta trait é o que o transporte consome, para o JSON do
//! erro ser escrito uma vez só em [`crate::adaptadores::entrada::http`].

/// Erro já traduzido para o envelope do contrato.
pub trait ErroDominio {
    /// Status HTTP da falha.
    fn status(&self) -> u16;

    /// Código estável do contrato (`error.code`).
    fn codigo(&self) -> &'static str;
}
