//! Apoio de teste compartilhado do `wyd-sim` (`S0`, decisão A de 2026-12-14).
//!
//! O antigo marcador `src/fixtures` virou este módulo de teste: os JSON versionados
//! continuam em `tests/fixtures/sim/` e a leitura não é produção do crate.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Diretório das fixtures JSON versionadas.
pub fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sim")
}

/// Lê uma fixture JSON do disco; arquivo ausente ou JSON inválido reprova o teste.
pub fn ler(nome: &str) -> Value {
    let caminho = dir().join(nome);
    let texto = fs::read_to_string(&caminho)
        .unwrap_or_else(|erro| panic!("fixture ausente {}: {erro}", caminho.display()));
    serde_json::from_str(&texto)
        .unwrap_or_else(|erro| panic!("{} não é JSON válido: {erro}", caminho.display()))
}

/// Extrai um inteiro `u32` de campo obrigatório.
pub fn numero(valor: &Value, chave: &str, fixture: &str) -> u32 {
    valor
        .get(chave)
        .and_then(Value::as_u64)
        .unwrap_or_else(|| panic!("{fixture}: campo {chave} ausente ou não inteiro"))
        .try_into()
        .unwrap_or_else(|_| panic!("{fixture}: {chave} fora de u32"))
}

/// Extrai um inteiro `u64` de campo obrigatório.
pub fn numero_u64(valor: &Value, chave: &str, fixture: &str) -> u64 {
    valor
        .get(chave)
        .and_then(Value::as_u64)
        .unwrap_or_else(|| panic!("{fixture}: campo {chave} ausente ou não inteiro"))
}

/// Extrai um booleano de campo obrigatório.
pub fn booleano(entrada: &Value, chave: &str, fixture: &str) -> bool {
    entrada
        .get(chave)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| panic!("{fixture}: entrada.{chave} ausente ou não booleano"))
}

/// Valida e clona a lista de vetores de uma fixture.
pub fn vetores(fixture: &str, valor: &Value) -> Vec<Value> {
    valor
        .get("vetores")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("{fixture}: sem array `vetores`"))
        .iter()
        .map(|vetor| {
            let id = vetor
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{fixture}: vetor sem `id`"));
            assert!(
                !id.is_empty(),
                "{fixture}: `id` de vetor não pode ser vazio"
            );
            vetor.clone()
        })
        .collect()
}
