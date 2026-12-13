//! Hash canônico do corpo de uma requisição (idempotência do contrato C4).
//!
//! Um só recorte para todos os agregados: chaves ordenadas, sem espaço.

use serde_json::Value;

/// SHA-256 do JSON canônico do corpo (chaves ordenadas, sem espaço).
///
/// É o **único** hash da idempotência, e vale para o `body_sha256` gravado no ledger. Se cada
/// agregado usasse um recorte diferente (texto com `trim`, por exemplo), a mesma chave com o
/// mesmo corpo reordenado daria hashes diferentes e o replay viraria `IdempotenciaReusada`
/// (defeito medido em 2026-12-13 no retry de `failed` do `wyd-admin`).
///
/// Corpo que não é JSON cai no texto sem espaço nas pontas.
#[must_use]
pub fn hash_canonico(corpo: &str) -> String {
    let bytes = match serde_json::from_str::<Value>(corpo) {
        Ok(valor) => {
            let mut canonico = String::with_capacity(corpo.len());
            escrever_canonico(&valor, &mut canonico);
            canonico
        }
        Err(_) => corpo.trim().to_string(),
    };
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes.as_bytes());
    let mut saida = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(saida, "{byte:02x}");
    }
    saida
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
            for (indice, item) in itens.iter().enumerate() {
                if indice > 0 {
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
            for (indice, chave) in chaves.iter().enumerate() {
                if indice > 0 {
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

#[cfg(test)]
mod testes {
    use super::hash_canonico;

    #[test]
    fn hash_ignora_ordem_e_espaco() {
        assert_eq!(
            hash_canonico("{\"b\":1,\"a\":2}"),
            hash_canonico("{ \"a\" : 2, \"b\" : 1 }")
        );
    }

    #[test]
    fn hash_distingue_corpo() {
        assert_ne!(hash_canonico("{\"a\":1}"), hash_canonico("{\"a\":2}"));
    }

    #[test]
    fn texto_sem_json_usa_trim() {
        assert_eq!(hash_canonico(" x "), hash_canonico("x"));
    }
}
