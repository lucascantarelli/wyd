//! Alvo `contrato` — as fórmulas puras contra a fixture documentada.
//!
//! O `wyd-sim` não abre socket nem banco: o contrato aqui é o vetor versionado em
//! `tests/fixtures/sim/*.json`. Um assunto compara a saída das fórmulas com o vetor; outro
//! carrega a fixture do disco e prova que ela continua sendo o oráculo. As guardas da `S5`
//! ficam no alvo `qualidade`.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`. O alvo `propriedade`
//! (`tests/propriedade.rs`) cobre a invariante de qualquer seed.

#[path = "comum/mod.rs"]
mod comum;

#[path = "contrato/fixtures.rs"]
mod fixtures;

#[path = "contrato/formulas.rs"]
mod formulas;
