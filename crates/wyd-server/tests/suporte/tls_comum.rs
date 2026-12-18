#![allow(dead_code)]

//! Material TLS efêmero (rcgen) e cliente TLS síncrono para os testes da FATIA-002.
//!
//! O material nasce em processo: CA self-signed, certificado do servidor e certificado do
//! cliente (`wyd-admin`). Nenhum arquivo versionado ou CA de desenvolvimento é usado; os testes
//! e2e gravam o material num diretório temporário para o processo real ler.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rcgen::{
    BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyUsagePurpose,
};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{ClientConfig, RootCertStore};

/// Material completo da CA de teste e dos dois certificados emitidos por ela.
#[derive(Clone)]
pub struct MaterialTls {
    pub ca_pem: String,
    pub server_cert_pem: String,
    pub server_key_pem: String,
    pub client_cert_pem: String,
    pub client_key_pem: String,
}

impl MaterialTls {
    /// Gera CA, servidor (com os SANs dados) e cliente (`clientAuth`).
    pub fn gerar(sans: &[&str]) -> Self {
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
        let mut server_params = CertificateParams::new(
            sans.iter()
                .map(|san| (*san).to_string())
                .collect::<Vec<_>>(),
        )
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

        Self {
            ca_pem: ca_cert.pem(),
            server_cert_pem: server_cert.pem(),
            server_key_pem: server_key.serialize_pem(),
            client_cert_pem: client_cert.pem(),
            client_key_pem: client_key.serialize_pem(),
        }
    }

    /// Material padrão do servidor: aceita `localhost`, os nomes dos canais e loopback.
    pub fn padrao() -> Self {
        Self::gerar(&[
            "localhost",
            "server-canal-1",
            "server-canal-2",
            "127.0.0.1",
            "127.0.0.2",
        ])
    }

    /// Grava os seis arquivos (inclusive `ca.key` não é gerado aqui) no diretório dado.
    pub fn escrever_em(&self, dir: &Path) -> CaminhosTls {
        std::fs::create_dir_all(dir).expect("diretório de certificados");
        let caminho = |nome: &str| dir.join(nome);
        std::fs::write(caminho("ca.crt"), &self.ca_pem).expect("ca.crt");
        std::fs::write(caminho("server.crt"), &self.server_cert_pem).expect("server.crt");
        std::fs::write(caminho("server.key"), &self.server_key_pem).expect("server.key");
        std::fs::write(caminho("client.crt"), &self.client_cert_pem).expect("client.crt");
        std::fs::write(caminho("client.key"), &self.client_key_pem).expect("client.key");
        CaminhosTls {
            ca: caminho("ca.crt"),
            server_cert: caminho("server.crt"),
            server_key: caminho("server.key"),
            client_cert: caminho("client.crt"),
            client_key: caminho("client.key"),
        }
    }
}

/// Caminhos dos arquivos TLS gravados para o processo real ler do ambiente.
#[derive(Clone)]
pub struct CaminhosTls {
    pub ca: PathBuf,
    pub server_cert: PathBuf,
    pub server_key: PathBuf,
    pub client_cert: PathBuf,
    pub client_key: PathBuf,
}

fn certificados(pem: &str) -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(pem.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .expect("certificado PEM")
}

/// Configuração de cliente TLS 1.3 com a CA dada e identidade opcional.
#[allow(deprecated)] // `ring` é o provedor escolhido no workspace; o aviso de PQ é do backend.
pub fn configuracao_cliente(
    ca_pem: &str,
    identidade: Option<(&str, &str)>,
    protocolos: &[&'static rustls::SupportedProtocolVersion],
) -> Arc<ClientConfig> {
    let provedor = Arc::new(rustls::crypto::ring::default_provider());
    let mut raizes = RootCertStore::empty();
    for cert in certificados(ca_pem) {
        raizes.add(cert).expect("CA no store");
    }
    let construtor = ClientConfig::builder_with_provider(provedor)
        .with_protocol_versions(protocolos)
        .expect("versao TLS")
        .with_root_certificates(raizes);
    let config = match identidade {
        Some((cert_pem, key_pem)) => {
            let certs = certificados(cert_pem);
            let chave =
                PrivateKeyDer::from_pem_slice(key_pem.as_bytes()).expect("chave do cliente");
            construtor
                .with_client_auth_cert(certs, chave)
                .expect("identidade do cliente")
        }
        None => construtor.with_no_client_auth(),
    };
    Arc::new(config)
}

/// Configuração TLS 1.3 com o material padrão (CA + identidade de cliente).
pub fn configuracao_padrao(material: &MaterialTls) -> Arc<ClientConfig> {
    configuracao_cliente(
        &material.ca_pem,
        Some((&material.client_cert_pem, &material.client_key_pem)),
        &[&rustls::version::TLS13],
    )
}

/// Faz uma requisição HTTP sobre TLS e devolve a resposta bruta.
///
/// Falha de handshake (sem certificado, CA errada, hostname errado, versão/tempo) volta como `Err`;
/// nesse caso nenhum byte HTTP foi escrito no servidor.
pub fn requisitar_tls(
    endereco: &str,
    config: Arc<ClientConfig>,
    servidor: &str,
    requisicao: &str,
) -> Result<String, String> {
    let nome = ServerName::try_from(servidor.to_owned()).map_err(|erro| erro.to_string())?;
    let conexao = rustls::ClientConnection::new(config, nome).map_err(|erro| erro.to_string())?;
    let tcp = TcpStream::connect(endereco).map_err(|erro| format!("conecta {endereco}: {erro}"))?;
    tcp.set_read_timeout(Some(Duration::from_secs(5))).ok();
    tcp.set_write_timeout(Some(Duration::from_secs(5))).ok();
    let mut fluxo = rustls::StreamOwned::new(conexao, tcp);
    fluxo
        .write_all(requisicao.as_bytes())
        .map_err(|erro| format!("handshake/escrita: {erro}"))?;
    fluxo
        .flush()
        .map_err(|erro| format!("handshake/flush: {erro}"))?;
    let mut resposta = Vec::new();
    let mut bloco = [0u8; 4096];
    loop {
        match fluxo.read(&mut bloco) {
            Ok(0) => break,
            Ok(n) => {
                resposta.extend_from_slice(&bloco[..n]);
                if resposta_completa(&resposta) {
                    break;
                }
            }
            Err(erro) if resposta.is_empty() => {
                return Err(format!("handshake/leitura: {erro}"));
            }
            Err(_) => break,
        }
    }
    Ok(String::from_utf8_lossy(&resposta).into_owned())
}

fn resposta_completa(bruto: &[u8]) -> bool {
    let Some(fim) = bruto.windows(4).position(|janela| janela == b"\r\n\r\n") else {
        return false;
    };
    let cabecalhos = String::from_utf8_lossy(&bruto[..fim]);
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
    bruto.len() >= fim + 4 + tamanho
}
