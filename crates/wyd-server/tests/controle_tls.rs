//! Handshake mTLS do controle administrativo (`ADR-OPS-0022`, FATIA-002).
//!
//! O alvo gera a própria CA com `rcgen` em processo: sem material versionado, sem serviço de PKI.
//! Prova o positivo (ack `200` e auditoria), os três negativos (sem certificado, CA errada e
//! hostname errado), que nenhum comando entra na fila quando o handshake falha e que `401`/`403`
//! continuam iguais sobre TLS.

#[path = "suporte/tls_comum.rs"]
mod tls_comum;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tls_comum::{
    configuracao_cliente, configuracao_padrao, requisitar_tls, CaminhosTls, MaterialTls,
};
use wyd_server::adaptador::entrada::http::controle::Controle;
use wyd_server::adaptador::entrada::http::controle_tls::{carregar_configuracao, servir_listener};

struct PastaTemporaria(PathBuf);

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn pasta_temporaria(rotulo: &str) -> PastaTemporaria {
    let dir =
        std::env::temp_dir().join(format!("wyd-controle-tls-{}-{rotulo}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    PastaTemporaria(dir)
}

struct ServidorTls {
    endereco: String,
    _pasta: PastaTemporaria,
    _caminhos: CaminhosTls,
}

fn subir_servidor(material: &MaterialTls, rotulo: &str) -> (ServidorTls, Arc<Controle>) {
    let pasta = pasta_temporaria(rotulo);
    let caminhos = material.escrever_em(&pasta.0);
    let configuracao =
        carregar_configuracao(&caminhos.server_cert, &caminhos.server_key, &caminhos.ca)
            .expect("configuracao TLS");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind do controle");
    let endereco = listener.local_addr().expect("endereco").to_string();
    let controle = Arc::new(Controle::novo("segredo", 8192));
    let para_servidor = Arc::clone(&controle);
    std::thread::spawn(move || {
        let _ = servir_listener(listener, configuracao, para_servidor);
    });
    for _ in 0..40 {
        if TcpStream::connect(&endereco).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    (
        ServidorTls {
            endereco,
            _pasta: pasta,
            _caminhos: caminhos,
        },
        controle,
    )
}

fn post(token: Option<&str>, papel: Option<&str>, corpo: &str) -> String {
    let auth = token
        .map(|token| format!("Authorization: Bearer {token}\r\n"))
        .unwrap_or_default();
    let papel = papel
        .map(|papel| format!("X-WYD-Role: {papel}\r\n"))
        .unwrap_or_default();
    format!(
        "POST /internal/v1/control HTTP/1.1\r\nHost: localhost\r\n{auth}X-Trace-Id: t9\r\n{papel}Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

#[test]
fn handshake_positivo_entrega_ack_e_audita() {
    let material = MaterialTls::padrao();
    let (servidor, controle) = subir_servidor(&material, "positivo");
    let resposta = requisitar_tls(
        &servidor.endereco,
        configuracao_padrao(&material),
        "localhost",
        &post(
            Some("segredo"),
            None,
            "{\"action\":\"kick\",\"session_id\":7}",
        ),
    )
    .expect("handshake positivo");
    assert!(resposta.starts_with("HTTP/1.1 200 OK"), "{resposta}");
    assert!(resposta.contains("{\"delivered_to\":1}"), "{resposta}");
    assert_eq!(controle.auditoria().len(), 1);
    assert_eq!(controle.pendentes(), 1);
}

#[test]
fn sem_certificado_de_cliente_falha_no_handshake() {
    let material = MaterialTls::padrao();
    let (servidor, controle) = subir_servidor(&material, "sem-certificado");
    let cliente = configuracao_cliente(&material.ca_pem, None, &[&rustls::version::TLS13]);
    let erro = requisitar_tls(
        &servidor.endereco,
        cliente,
        "localhost",
        &post(
            Some("segredo"),
            None,
            "{\"action\":\"kick\",\"session_id\":7}",
        ),
    )
    .expect_err("sem certificado de cliente deve falhar");
    assert!(!erro.is_empty());
    assert_eq!(controle.pendentes(), 0);
    assert!(controle.auditoria().is_empty());
}

#[test]
fn ca_errada_falha_no_handshake() {
    let material = MaterialTls::padrao();
    let outra_ca = MaterialTls::padrao();
    let (servidor, controle) = subir_servidor(&material, "ca-errada");
    let cliente = configuracao_padrao(&outra_ca);
    let erro = requisitar_tls(
        &servidor.endereco,
        cliente,
        "localhost",
        &post(
            Some("segredo"),
            None,
            "{\"action\":\"kick\",\"session_id\":7}",
        ),
    )
    .expect_err("cliente de outra CA deve falhar");
    assert!(!erro.is_empty());
    assert_eq!(controle.pendentes(), 0);
    assert!(controle.auditoria().is_empty());
}

#[test]
fn hostname_errado_falha_no_handshake() {
    let material = MaterialTls::gerar(&["servidor-errado"]);
    let (servidor, controle) = subir_servidor(&material, "hostname-errado");
    let erro = requisitar_tls(
        &servidor.endereco,
        configuracao_padrao(&material),
        "localhost",
        &post(
            Some("segredo"),
            None,
            "{\"action\":\"kick\",\"session_id\":7}",
        ),
    )
    .expect_err("hostname fora do SAN deve falhar");
    assert!(!erro.is_empty());
    assert_eq!(controle.pendentes(), 0);
    assert!(controle.auditoria().is_empty());
}

#[test]
fn token_ausente_e_papel_member_sobre_tls() {
    let material = MaterialTls::padrao();
    let (servidor, controle) = subir_servidor(&material, "auth");
    let cliente = configuracao_padrao(&material);

    let sem_token = requisitar_tls(
        &servidor.endereco,
        Arc::clone(&cliente),
        "localhost",
        &post(None, None, "{\"action\":\"kick\",\"session_id\":7}"),
    )
    .expect("TLS");
    assert!(
        sem_token.starts_with("HTTP/1.1 401 Unauthorized"),
        "{sem_token}"
    );

    let sem_permissao = requisitar_tls(
        &servidor.endereco,
        cliente,
        "localhost",
        &post(
            Some("segredo"),
            Some("member"),
            "{\"action\":\"kick\",\"session_id\":7}",
        ),
    )
    .expect("TLS");
    assert!(
        sem_permissao.starts_with("HTTP/1.1 403 Forbidden"),
        "{sem_permissao}"
    );
    assert_eq!(controle.pendentes(), 0);
    assert!(controle.auditoria().is_empty());
}

#[test]
fn cliente_lento_e_encerrado_pelo_timeout_de_atendimento() {
    let material = MaterialTls::padrao();
    let (servidor, controle) = subir_servidor(&material, "timeout");
    let nome = rustls::pki_types::ServerName::try_from("localhost".to_owned()).expect("nome");
    let conexao =
        rustls::ClientConnection::new(configuracao_padrao(&material), nome).expect("cliente TLS");
    let tcp = TcpStream::connect(&servidor.endereco).expect("conecta");
    tcp.set_read_timeout(Some(Duration::from_secs(6))).ok();
    tcp.set_write_timeout(Some(Duration::from_secs(2))).ok();
    let mut fluxo = rustls::StreamOwned::new(conexao, tcp);
    fluxo
        .write_all(b"POST /internal/v1/control HTTP/1.1\r\n")
        .expect("envia linha inicial");
    fluxo.flush().expect("flush");

    let inicio = Instant::now();
    let mut bloco = [0u8; 64];
    loop {
        match fluxo.read(&mut bloco) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
    }
    let decorrido = inicio.elapsed();
    assert!(
        decorrido >= Duration::from_secs(1) && decorrido < Duration::from_secs(5),
        "conexão lenta precisa ser encerrada no timeout de atendimento: {decorrido:?}"
    );
    assert_eq!(controle.pendentes(), 0);
    assert!(controle.auditoria().is_empty());
}
