//! Testes do cliente de controle.

use super::cliente_controle::*;
use super::configuracao::*;
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::dominio::controle::transmissao::EscopoBroadcast;
use rcgen::{
    BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyUsagePurpose,
};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::server::WebPkiClientVerifier;
use rustls::{RootCertStore, ServerConfig};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

#[derive(Clone)]
struct Material {
    ca: String,
    server_cert: String,
    server_key: String,
    client_cert: String,
    client_key: String,
}

fn gerar_material() -> Material {
    let ca_key = rcgen::KeyPair::generate().expect("chave da CA");
    let mut ca_params = CertificateParams::new(Vec::new()).expect("params da CA");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];
    let ca_cert = ca_params.self_signed(&ca_key).expect("CA self-signed");
    let issuer = Issuer::new(ca_params, ca_key);

    let server_key = rcgen::KeyPair::generate().expect("chave do servidor");
    let mut server_params =
        CertificateParams::new(vec!["localhost".to_string(), "127.0.0.1".to_string()])
            .expect("params do servidor");
    server_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    server_params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyEncipherment,
    ];
    let server_cert = server_params
        .signed_by(&server_key, &issuer)
        .expect("certificado do servidor");

    let client_key = rcgen::KeyPair::generate().expect("chave do cliente");
    let mut client_params = CertificateParams::new(Vec::new()).expect("params do cliente");
    client_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
    client_params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    let client_cert = client_params
        .signed_by(&client_key, &issuer)
        .expect("certificado do cliente");

    Material {
        ca: ca_cert.pem(),
        server_cert: server_cert.pem(),
        server_key: server_key.serialize_pem(),
        client_cert: client_cert.pem(),
        client_key: client_key.serialize_pem(),
    }
}

fn certificados(pem: &str) -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(pem.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .expect("certificado PEM")
}

#[allow(deprecated)] // `ring` é o provedor escolhido no workspace; o aviso de PQ é do backend.
fn configuracao_servidor(material: &Material) -> Arc<ServerConfig> {
    let provedor = Arc::new(rustls::crypto::ring::default_provider());
    let mut raizes = RootCertStore::empty();
    for cert in certificados(&material.ca) {
        raizes.add(cert).expect("CA no store");
    }
    let verificador =
        WebPkiClientVerifier::builder_with_provider(Arc::new(raizes), Arc::clone(&provedor))
            .build()
            .expect("verificador de cliente");
    let chave =
        PrivateKeyDer::from_pem_slice(material.server_key.as_bytes()).expect("chave do servidor");
    let config = ServerConfig::builder_with_provider(provedor)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("TLS 1.3")
        .with_client_cert_verifier(verificador)
        .with_single_cert(certificados(&material.server_cert), chave)
        .expect("config do servidor");
    Arc::new(config)
}

async fn servidor_fake(
    material: Material,
    entregues: u32,
    corpo_esperado: Value,
) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let aceitador = TlsAcceptor::from(configuracao_servidor(&material));
    let handle = tokio::spawn(async move {
        let (conexao, _) = listener.accept().await.unwrap();
        let mut socket = aceitador.accept(conexao).await.unwrap();
        let mut dados = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            let n = socket.read(&mut buffer).await.unwrap();
            if n == 0 {
                break;
            }
            dados.extend_from_slice(&buffer[..n]);
            if let Some(fim) = dados.windows(4).position(|janela| janela == b"\r\n\r\n") {
                let cabecalhos = String::from_utf8_lossy(&dados[..fim + 4]).to_string();
                let tamanho = cabecalhos
                    .lines()
                    .find_map(|linha| {
                        let (nome, valor) = linha.split_once(':')?;
                        nome.trim()
                            .eq_ignore_ascii_case("content-length")
                            .then(|| valor.trim().parse::<usize>().ok())
                            .flatten()
                    })
                    .unwrap_or(0);
                while dados.len() < fim + 4 + tamanho {
                    let n = socket.read(&mut buffer).await.unwrap();
                    if n == 0 {
                        break;
                    }
                    dados.extend_from_slice(&buffer[..n]);
                }
                break;
            }
        }
        let texto = String::from_utf8_lossy(&dados).to_string();
        let corpo = texto
            .split_once("\r\n\r\n")
            .map(|(_, corpo)| corpo)
            .unwrap_or("");
        let recebido: Value = serde_json::from_str(corpo).unwrap();
        assert_eq!(recebido, corpo_esperado);
        let resposta = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                json!({ "delivered_to": entregues }).to_string().len(),
                json!({ "delivered_to": entregues })
            );
        socket.write_all(resposta.as_bytes()).await.unwrap();
        texto
    });
    (format!("https://{endereco}/internal/v1/control"), handle)
}

fn config_com_tls(urls: &str, material: &Material) -> ConfigControle {
    ConfigControle::de_texto(urls, "segredo-de-teste")
        .unwrap()
        .com_tls(
            material.ca.clone().into_bytes(),
            material.client_cert.clone().into_bytes(),
            material.client_key.clone().into_bytes(),
        )
}

#[test]
fn config_le_mapa_e_redige_token() {
    let config = ConfigControle::de_texto(
        "1:1=https://127.0.0.1:7111/internal/v1/control",
        "segredo-de-teste",
    )
    .unwrap();
    assert_eq!(
        config.destino(1, 1),
        Some("https://127.0.0.1:7111/internal/v1/control")
    );
    assert!(!format!("{config:?}").contains("segredo-de-teste"));
    assert_eq!(
        ConfigControle::de_texto("1:1=https://127.0.0.1/x", "").unwrap_err(),
        ErroConfigControle::TokenAusente
    );
}

#[test]
fn config_recusa_entrada_fora_do_contrato() {
    for urls in [
        "1:1",
        "10:1=https://127.0.0.1/x",
        "1:0=https://127.0.0.1/x",
        "1:1=http://127.0.0.1/x",
        "1:1=ftp://127.0.0.1/x",
        "1:1=https://usuario:senha@127.0.0.1/x",
        "1:1=https://127.0.0.1/x,1:1=https://127.0.0.1/y",
    ] {
        assert_eq!(
            ConfigControle::de_texto(urls, "segredo").unwrap_err(),
            ErroConfigControle::Entrada,
            "{urls}"
        );
    }
}

#[test]
fn cliente_sem_material_tls_recusa_montar() {
    let config =
        ConfigControle::de_texto("1:1=https://127.0.0.1:7111/internal/v1/control", "segredo")
            .unwrap();
    assert_eq!(
        ClienteControle::novo(config).unwrap_err(),
        ErroConfigControle::TlsAusente
    );
}

#[tokio::test]
async fn kick_envia_corpo_e_le_ack() {
    let material = gerar_material();
    let (url, servidor) = servidor_fake(
        material.clone(),
        1,
        json!({ "action": "kick", "session_id": 88 }),
    )
    .await;
    let config = config_com_tls(&format!("1:2={url}"), &material);
    let cliente = ClienteControle::novo(config).unwrap();
    assert_eq!(cliente.kick(1, 2, 88).await, Ok(1));
    let texto = servidor.await.unwrap();
    let minusculo = texto.to_ascii_lowercase();
    assert!(minusculo.contains("authorization: bearer segredo-de-teste"));
    assert!(texto.contains("POST /internal/v1/control HTTP/1.1"));
}

#[tokio::test]
async fn broadcast_all_soma_processos() {
    let material = gerar_material();
    let (url1, servidor1) = servidor_fake(
        material.clone(),
        2,
        json!({ "action": "broadcast", "message": "reinício", "scope": { "all": true } }),
    )
    .await;
    let (url2, servidor2) = servidor_fake(
        material.clone(),
        3,
        json!({ "action": "broadcast", "message": "reinício", "scope": { "all": true } }),
    )
    .await;
    let config = config_com_tls(&format!("1:1={url1},1:2={url2}"), &material);
    let cliente = ClienteControle::novo(config).unwrap();
    assert_eq!(
        cliente.broadcast(EscopoBroadcast::Todos, "reinício").await,
        Ok(5)
    );
    servidor1.await.unwrap();
    servidor2.await.unwrap();
}
