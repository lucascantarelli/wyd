//! Moderação contra PostgreSQL real: escrita, idempotência e HTTP.
#![cfg(feature = "pg")]

use crate::comum::banco::*;
use wyd_admin::dominio::moderacao::ErroModeracao;

fn pedido(conta: i64, staff: i64, chave: &str, corpo: &str) -> PedidoModeracao {
    PedidoModeracao {
        conta_id: conta,
        staff_person_id: staff,
        trace_id: "trace-pg".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoModeracao::de_json(corpo).expect("corpo do teste"),
    }
}

async fn executar(
    banco: &Banco,
    conta: i64,
    staff: i64,
    chave: &str,
    corpo: &str,
) -> Result<ResultadoModeracao, ErroModeracao> {
    banco.moderar(&pedido(conta, staff, chave, corpo)).await
}
mod escrita;
mod http;
mod idempotencia;
