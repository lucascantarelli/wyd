//! Hash SHA-256 do JSON canônico do corpo (chaves ordenadas, sem espaço).
//!
//! Regra pura: usa `serde_json` e `sha2`; não toca em banco nem em rede.

use serde_json::Value;
use sha2::{Digest, Sha256};

/// Calcula o SHA-256 de `dados` em hexadecimal minúsculo.
pub fn sha256_hex(dados: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(dados.as_bytes());
    let digest = hasher.finalize();
    let mut saida = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

/// Serializa `corpo` na forma canônica do contrato (chaves ordenadas, sem espaço).
///
/// Usa `serde_json` para ler o JSON e ordena as chaves de cada objeto; a
/// serialização de texto e de número é a do próprio `serde_json` (com
/// `float_roundtrip`). Devolve `None` quando `corpo` não é JSON válido.
pub fn canonicalizar(corpo: &str) -> Option<String> {
    let valor: Value = serde_json::from_str(corpo).ok()?;
    let mut saida = String::with_capacity(corpo.len());
    escrever_canonico(&valor, &mut saida);
    Some(saida)
}

/// Alias em inglês para [`canonicalizar`].
pub fn canonical_json(corpo: &str) -> Option<String> {
    canonicalizar(corpo)
}

/// SHA-256 do JSON canônico; se o corpo não for JSON, usa o texto sem espaços nas pontas.
pub fn hash_canonico(corpo: &str) -> String {
    match canonicalizar(corpo) {
        Some(canonico) => sha256_hex(&canonico),
        None => sha256_hex(corpo.trim()),
    }
}

/// Alias em inglês para [`hash_canonico`].
pub fn canonical_hash(corpo: &str) -> String {
    hash_canonico(corpo)
}

fn escrever_canonico(valor: &Value, saida: &mut String) {
    match valor {
        Value::Null => saida.push_str("null"),
        Value::Bool(b) => saida.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => saida.push_str(&n.to_string()),
        Value::String(s) => {
            let texto = serde_json::to_string(s).expect("string JSON sempre serializável");
            saida.push_str(&texto);
        }
        Value::Array(itens) => {
            saida.push('[');
            for (i, item) in itens.iter().enumerate() {
                if i > 0 {
                    saida.push(',');
                }
                escrever_canonico(item, saida);
            }
            saida.push(']');
        }
        Value::Object(mapa) => {
            let mut chaves: Vec<&String> = mapa.keys().collect();
            chaves.sort();
            saida.push('{');
            for (i, chave) in chaves.iter().enumerate() {
                if i > 0 {
                    saida.push(',');
                }
                let nome = serde_json::to_string(chave).expect("chave JSON sempre serializável");
                saida.push_str(&nome);
                saida.push(':');
                if let Some(item) = mapa.get(*chave) {
                    escrever_canonico(item, saida);
                }
            }
            saida.push('}');
        }
    }
}
