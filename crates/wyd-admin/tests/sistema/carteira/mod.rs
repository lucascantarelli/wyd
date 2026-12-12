//! Carteira contra PostgreSQL real: escrita, idempotência e HTTP.
#![cfg(feature = "pg")]

use crate::comum::banco::*;
use wyd_admin::dominio::carteira::ErroCarteira;

fn pedido_ajuste(conta: i64, staff: i64, chave: &str, corpo: &str) -> PedidoAjuste {
    PedidoAjuste {
        conta_id: conta,
        staff_person_id: staff,
        trace_id: "trace-carteira".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoAjuste::de_json(corpo).expect("corpo do teste"),
    }
}

async fn ajustar(
    banco: &Banco,
    conta: i64,
    staff: i64,
    chave: &str,
    corpo: &str,
) -> Result<ResultadoAjuste, ErroCarteira> {
    banco
        .ajustar_carteira(&pedido_ajuste(conta, staff, chave, corpo))
        .await
}
mod escrita;
mod http;
mod idempotencia;
