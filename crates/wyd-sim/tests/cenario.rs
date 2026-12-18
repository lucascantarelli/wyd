//! Alvo `cenario` — paridade do cenário pela fixture versionada (`S4`).
//!
//! A fixture fixa entrada, relatório canônico e hash; repetir a execução com a mesma
//! entrada precisa devolver o mesmo texto e o mesmo hash. Ela fica fora de
//! `tests/fixtures/sim/` para manter aquele diretório só com as fixtures de fórmula.

#[path = "cenario/paridade.rs"]
mod paridade;
