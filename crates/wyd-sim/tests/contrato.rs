//! Alvo `contrato` — as fórmulas puras contra a fixture documentada e as guardas da `S5`.
//!
//! O `wyd-sim` não abre socket nem banco: o contrato aqui é o vetor versionado em
//! `tests/fixtures/sim/*.json`. Um assunto compara a saída das fórmulas com o vetor; outro
//! carrega a fixture do disco e prova que ela continua sendo o oráculo; `guardas` prova que
//! `src/` não faz IO e que `src/` e `tests/` ficam no teto de 300 linhas.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`. O alvo `propriedade`
//! (`tests/propriedade.rs`) cobre a invariante de qualquer seed.

#[path = "comum/mod.rs"]
mod comum;

#[path = "contrato/fixtures.rs"]
mod fixtures;

#[path = "contrato/formulas.rs"]
mod formulas;

#[path = "contrato/guardas.rs"]
mod guardas;
