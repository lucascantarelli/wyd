//! Testes das rotas e da rota de saída do mercado.

use super::comum::rota_saida;
use super::*;

#[test]
fn cada_operacao_usa_metodo_e_rota_do_contrato() {
    assert_eq!(CHAMADOR, "portal");
    assert_eq!(METODO, "POST");
    assert_eq!(ROTA_CUSTODIA, "/characters/{id}/escrow");
    assert_eq!(ROTA_ENTREGA, "/escrows/{id}/deliver");
    assert_eq!(ROTA_DEVOLUCAO, "/escrows/{id}/return");
    assert_eq!(ROTA_CANCELAMENTO, "/escrows/{id}/cancel");
    assert_eq!(rota_saida(Some("disputa")), ROTA_DEVOLUCAO);
    assert_eq!(rota_saida(None), ROTA_CANCELAMENTO);
}
