//! Controle HTTP no mesmo listener das sondas (`LAC-ADM-03`).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use wyd_server::adaptador::entrada::http::{controle::Controle, servir_com_controle};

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

fn post(corpo: &str, token: Option<&str>, papel: Option<&str>) -> String {
    let auth = token
        .map(|t| format!("Authorization: Bearer {t}\r\n"))
        .unwrap_or_default();
    let papel = papel
        .map(|p| format!("X-WYD-Role: {p}\r\n"))
        .unwrap_or_default();
    format!(
        "POST /internal/v1/control HTTP/1.1\r\nHost: localhost\r\n{auth}X-Trace-Id: t9\r\n{papel}Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

#[test]
fn controle_convive_com_health_e_audita() {
    let endereco = porta_livre();
    let controle = Arc::new(Controle::novo("segredo", 8192));
    let para_servidor = Arc::clone(&controle);
    let bind = endereco.clone();
    std::thread::spawn(move || {
        let _ = servir_com_controle(&bind, true, vec![0; 2], para_servidor);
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
    assert!(saude.starts_with("HTTP/1.1 200 OK"));

    let ok = requisitar(
        &endereco,
        &post(
            "{\"action\":\"kick\",\"session_id\":7}",
            Some("segredo"),
            None,
        ),
    );
    assert!(ok.starts_with("HTTP/1.1 200 OK"), "{ok}");
    assert!(ok.contains("{\"delivered_to\":1}"));
    assert_eq!(controle.auditoria().len(), 1);

    let sem_token = requisitar(
        &endereco,
        &post("{\"action\":\"kick\",\"session_id\":7}", None, None),
    );
    assert!(
        sem_token.starts_with("HTTP/1.1 401 Unauthorized"),
        "{sem_token}"
    );

    let sem_permissao = requisitar(
        &endereco,
        &post(
            "{\"action\":\"kick\",\"session_id\":7}",
            Some("segredo"),
            Some("member"),
        ),
    );
    assert!(
        sem_permissao.starts_with("HTTP/1.1 403 Forbidden"),
        "{sem_permissao}"
    );
    assert_eq!(controle.pendentes(), 1);
    assert_eq!(controle.auditoria().len(), 1);
}
