//! Contrato do endpoint de status (`serv00.htm`) e da sonda UDP — `wyd-server`.

use wyd_server::status::{eco_udp, online_por_canal, render_status_body, SONDA_UDP};

#[test]
fn corpo_um_numero_por_canal() {
    assert_eq!(render_status_body(&[0, 0]), "0\n0\n");
}

#[test]
fn corpo_nao_usa_virgula() {
    let corpo = render_status_body(&[1, 2, 3]);
    assert!(!corpo.contains(','));
}

#[test]
fn sonda_udp_eco() {
    assert_eq!(eco_udp(&SONDA_UDP), SONDA_UDP.to_vec());
}

#[test]
fn online_por_canal_preserva_ordem() {
    assert_eq!(online_por_canal(&[5, 1, 9]), vec![5, 1, 9]);
}
