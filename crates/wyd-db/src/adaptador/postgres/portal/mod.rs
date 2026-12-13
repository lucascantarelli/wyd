//! SQL do gateway do portal (`G2`/`G4`): pessoa, conta, CMS, painel e mercado.
//!
//! Cada módulo fala com tabelas e views de `portal`, `content` e `ops` que o `wyd_admin` passou a
//! poder ler e escrever na `0036`. A porta (`crate::porta::portal`) reexporta as funções; o admin
//! traduz o erro para o envelope do contrato.

pub mod auth;
pub mod cms;
pub mod conta;
pub mod erro;
pub mod leitura;
pub mod login;
pub mod mercado;

pub use erro::ErroPortalSql;

/// Converte o texto de `row_to_json` em valor JSON.
pub(crate) fn valor_json(texto: String) -> Result<serde_json::Value, ErroPortalSql> {
    serde_json::from_str(&texto).map_err(|_| ErroPortalSql::Interno)
}
