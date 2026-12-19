//! Sondas HTTP separadas do controle TLS (`LAC-ADM-03`, `ADR-OPS-0022`).
//!
//! O bind das sondas publica só `/health`, `/ready` e `/serv00.htm` sem certificado; o caminho
//! do controle responde `404` ali e só existe no listener TLS próprio.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use wyd_server::adaptador::entrada::http::saude::Prontidao;
use wyd_server::adaptador::entrada::http::{servir_sondas, servir_sondas_em};
use wyd_server::infra::metricas::ServiceMetrics;

fn porta_livre() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let endereco = listener.local_addr().expect("endereco");
    drop(listener);
    endereco.to_string()
}

fn requisitar(endereco: &str, bruto: &str) -> String {
    let mut conexao = TcpStream::connect(endereco).expect("conecta");
    conexao
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    conexao.write_all(bruto.as_bytes()).expect("envia");
    let mut resposta = String::new();
    conexao.read_to_string(&mut resposta).expect("le");
    resposta
}

#[test]
fn sondas_respondem_http_e_controle_nao_existe_no_bind_das_sondas() {
    let endereco = porta_livre();
    let bind = endereco.clone();
    std::thread::spawn(move || {
        let _ = servir_sondas(&bind, true, vec![0; 2]);
    });

    let mut saude = String::new();
    for _ in 0..20 {
        if let Ok(mut conexao) = TcpStream::connect(&endereco) {
            let _ = conexao
                .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
            let _ = conexao.read_to_string(&mut saude);
            if !saude.is_empty() {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(saude.starts_with("HTTP/1.1 200 OK"), "{saude}");
    assert!(saude.ends_with("{\"ok\":true}"), "{saude}");

    let ready = requisitar(
        &endereco,
        "GET /ready HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(ready.starts_with("HTTP/1.1 200 OK"), "{ready}");

    let controle = requisitar(
        &endereco,
        "GET /internal/v1/control HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(
        controle.starts_with("HTTP/1.1 404 Not Found"),
        "controle nao pode ser servido no bind das sondas: {controle}"
    );
}

fn subir_sondas() -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let endereco = listener.local_addr().expect("endereco");
    std::thread::spawn(move || {
        servir_sondas_em(
            listener,
            Arc::new(Prontidao::nova(0)),
            vec![0; 2],
            Arc::new(ServiceMetrics::new(2)),
        );
    });
    endereco
}

fn requisitar_tolerando_reset(endereco: std::net::SocketAddr, bruto: &str) -> String {
    let mut conexao = TcpStream::connect(endereco).expect("conecta");
    conexao
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    conexao
        .set_write_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    conexao.write_all(bruto.as_bytes()).expect("envia");
    let mut resposta = Vec::new();
    let mut bloco = [0u8; 1024];
    loop {
        match conexao.read(&mut bloco) {
            Ok(0) => break,
            Ok(n) => resposta.extend_from_slice(&bloco[..n]),
            Err(_) if !resposta.is_empty() => break,
            Err(erro) => panic!("le resposta: {erro}"),
        }
    }
    String::from_utf8_lossy(&resposta).into_owned()
}

#[test]
fn sondas_recusam_cabecalho_e_corpo_a_cima_do_teto_sem_alocar() {
    let endereco = subir_sondas();

    let corpo = requisitar_tolerando_reset(
        endereco,
        "GET /health HTTP/1.1\r\nHost: localhost\r\nContent-Length: 999999999999\r\n",
    );
    assert!(
        corpo.starts_with("HTTP/1.1 413 Payload Too Large"),
        "{corpo}"
    );
    assert!(corpo.ends_with("{\"erro\":\"corpo_grande\"}"), "{corpo}");

    let gigante = format!(
        "GET /health HTTP/1.1\r\nHost: localhost\r\nX-Grande: {}\n",
        "a".repeat(20 * 1024)
    );
    let cabecalho = requisitar_tolerando_reset(endereco, &gigante);
    assert!(
        cabecalho.starts_with("HTTP/1.1 413 Payload Too Large"),
        "{cabecalho}"
    );
    assert!(
        cabecalho.ends_with("{\"erro\":\"cabecalho_grande\"}"),
        "{cabecalho}"
    );

    let ok =
        requisitar_tolerando_reset(endereco, "GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(ok.starts_with("HTTP/1.1 200 OK"), "{ok}");
    assert!(ok.ends_with("{\"ok\":true}"), "{ok}");
}

#[test]
fn conexao_ociosa_e_encerrada_pelo_timeout_sem_prender_thread() {
    let endereco = subir_sondas();
    let mut ociosa = TcpStream::connect(endereco).expect("conecta");
    ociosa
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let inicio = Instant::now();

    let ok =
        requisitar_tolerando_reset(endereco, "GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(ok.starts_with("HTTP/1.1 200 OK"), "{ok}");

    let mut consumido = Vec::new();
    let lido = ociosa.read_to_end(&mut consumido);
    let decorrido = inicio.elapsed();
    assert!(
        lido.is_ok(),
        "o timeout deve encerrar a conexão ociosa: {lido:?}"
    );
    assert!(consumido.is_empty(), "conexão ociosa não recebe resposta");
    assert!(
        decorrido >= Duration::from_secs(1) && decorrido < Duration::from_secs(5),
        "a conexão ociosa precisa fechar no timeout: {decorrido:?}"
    );
}
