//! Sondas HTTP separadas do controle TLS (`LAC-ADM-03`, `ADR-OPS-0022`).
//!
//! O bind das sondas publica só `/health`, `/ready` e `/serv00.htm` sem certificado; o caminho
//! do controle responde `404` ali e só existe no listener TLS próprio.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use wyd_server::adaptador::entrada::http::servir_sondas;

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
