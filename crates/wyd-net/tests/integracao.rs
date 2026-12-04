//! Integração do transporte: framing local, limites, backpressure e métricas.

use std::net::IpAddr;

use wyd_net::backpressure::FilaSaida;
use wyd_net::error::Erro;
use wyd_net::observability::Metricas;
use wyd_net::rate_limit::{ConexoesPorIp, LimiteTaxa};
use wyd_net::validation::{enquadrar, ler_quadro, log_descarte, MAX_QUADRO};

fn ip() -> IpAddr {
    "127.0.0.1".parse().unwrap()
}

#[test]
fn quadro_valido_atravessa_e_resto_e_preservado() {
    let mut bytes = enquadrar(3, b"corpo").unwrap();
    bytes.extend_from_slice(&enquadrar(4, b"x").unwrap());
    let (primeiro, resto) = ler_quadro(&bytes).unwrap();
    assert_eq!(primeiro.tipo, 3);
    assert_eq!(primeiro.corpo, b"corpo");
    let (segundo, vazio) = ler_quadro(resto).unwrap();
    assert_eq!(segundo.tipo, 4);
    assert!(vazio.is_empty());
}

#[test]
fn corpo_acima_do_teto_reprova_no_enquadramento() {
    let grande = vec![0u8; MAX_QUADRO + 1];
    assert!(matches!(
        enquadrar(1, &grande),
        Err(Erro::AcimaDoLimite { .. })
    ));
}

#[test]
fn descarte_loga_metadados_sem_corpo() {
    let erro = Erro::PacoteMalformado {
        motivo: "corpo_truncado",
    };
    let linha = log_descarte(&erro, 12);
    assert_eq!(
        linha,
        "event=frame_descartado motivo=corpo_truncado bytes=12"
    );
}

#[test]
fn taxa_recusa_terceiro_evento_no_mesmo_instante() {
    let mut limite = LimiteTaxa::novo(1, 2).unwrap();
    assert!(limite.permitir(0));
    assert!(limite.permitir(0));
    assert!(!limite.permitir(0));
    assert!(limite.permitir(1_000));
}

#[test]
fn teto_por_ip_e_backpressure_sao_explicitos() {
    let mut conexoes = ConexoesPorIp::novo(1).unwrap();
    conexoes.abrir(ip()).unwrap();
    assert!(matches!(
        conexoes.abrir(ip()),
        Err(Erro::LimiteExcedido { .. })
    ));
    conexoes.fechar(ip());

    let fila = FilaSaida::nova(1).unwrap();
    fila.enviar().unwrap();
    assert!(matches!(fila.enviar(), Err(Erro::FilaCheia { .. })));
}

#[test]
fn metricas_renderizam_contadores_sem_payload() {
    let metricas = Metricas::novas();
    metricas.conexao_aberta();
    metricas.bytes_entrada(4);
    metricas.bytes_saida(8);
    metricas.erro();
    metricas.timeout();
    metricas.recusa();
    metricas.malformado();
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_connections_open 1"));
    assert!(texto.contains("wyd_net_bytes_in_total 4"));
    assert!(texto.contains("wyd_net_malformed_frames_total 1"));
    assert!(!texto.contains("corpo"));
}
