use crate::adaptador::postgres::conta as sql_conta;
use crate::adaptador::postgres::idempotencia as sql_idem;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use super::ErroContaDb;

pub(crate) fn map_sql(e: sqlx::Error) -> ErroContaDb {
    let code = e
        .as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned());
    match code.as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroContaDb::BancoIndisponivel,
        _ => ErroContaDb::ErroInterno,
    }
}

pub(crate) fn map_idem(e: sql_idem::ErroIdempotenciaSql) -> ErroContaDb {
    match e {
        sql_idem::ErroIdempotenciaSql::Reusada => ErroContaDb::IdempotenciaReusada,
        sql_idem::ErroIdempotenciaSql::EmExecucao => ErroContaDb::IdempotenciaEmExecucao,
        sql_idem::ErroIdempotenciaSql::BancoIndisponivel => ErroContaDb::BancoIndisponivel,
        sql_idem::ErroIdempotenciaSql::Interno => ErroContaDb::ErroInterno,
    }
}

pub(crate) fn hash_canonico(corpo: &str) -> String {
    // tenta canonicalizar JSON
    if let Ok(valor) = serde_json::from_str::<Value>(corpo) {
        let canonico = canonicalizar(&valor);
        return sha256_hex(&canonico);
    }
    sha256_hex(corpo.trim())
}

pub(crate) fn canonicalizar(valor: &Value) -> String {
    match valor {
        Value::Null => "null".to_string(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => serde_json::to_string(s).unwrap_or_default(),
        Value::Array(itens) => {
            let mut s = String::from("[");
            for (i, item) in itens.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&canonicalizar(item));
            }
            s.push(']');
            s
        }
        Value::Object(mapa) => {
            let mut chaves: Vec<&String> = mapa.keys().collect();
            chaves.sort();
            let mut s = String::from("{");
            for (i, chave) in chaves.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                let nome = serde_json::to_string(chave).unwrap_or_default();
                s.push_str(&nome);
                s.push(':');
                if let Some(item) = mapa.get(*chave) {
                    s.push_str(&canonicalizar(item));
                }
            }
            s.push('}');
            s
        }
    }
}

pub(crate) fn sha256_hex(dados: &str) -> String {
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
