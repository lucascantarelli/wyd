//! Prova da fronteira de leitura (`D3`): o caminho é plano, sem prefixo.
//!
//! O portal chama `${base}/news`; `/leitura/news` não é rota do contrato C4.

use wyd_admin::adaptadores::entrada::http::rotas::rota_conhecida;

#[test]
fn leitura_usa_caminho_plano_sem_prefixo() {
    assert!(
        rota_conhecida("GET", "/news"),
        "GET /news precisa ser rota conhecida"
    );
    assert!(
        !rota_conhecida("GET", "/leitura/news"),
        "/leitura/news não é rota do C4"
    );
}
