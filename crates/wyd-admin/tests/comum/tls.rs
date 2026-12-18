//! CA efêmera (`rcgen`) e servidor TLS 1.3 com cliente obrigatório para os testes `pg`.
//!
//! O material nasce em memória; nenhuma chave ou certificado é versionado. O servidor
//! falso dos cenários de kick/broadcast usa a mesma validação de cliente do `wyd-server`
//! (`WebPkiClientVerifier` sobre a CA interna), então o `ClienteControle` real negocia
//! mTLS de verdade em cada cenário.

use rcgen::{
    BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyUsagePurpose,
};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::server::WebPkiClientVerifier;
use rustls::{RootCertStore, ServerConfig};
use std::sync::Arc;

/// Material completo da CA de teste e dos certificados emitidos por ela.
pub struct MaterialTls {
    pub ca: String,
    pub server_cert: String,
    pub server_key: String,
    pub client_cert: String,
    pub client_key: String,
}

impl MaterialTls {
    /// Gera CA self-signed, servidor (`localhost`/`127.0.0.1`) e cliente `clientAuth`.
    pub fn gerar() -> Self {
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

        Self {
            ca: ca_cert.pem(),
            server_cert: server_cert.pem(),
            server_key: server_key.serialize_pem(),
            client_cert: client_cert.pem(),
            client_key: client_key.serialize_pem(),
        }
    }
}

fn certificados(pem: &str) -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(pem.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .expect("certificado PEM")
}

/// Configura TLS 1.3 no servidor falso exigindo certificado de cliente emitido pela CA.
#[allow(deprecated)] // `ring` é o provedor escolhido no workspace; o aviso de PQ é do backend.
pub fn configuracao_servidor(material: &MaterialTls) -> Arc<ServerConfig> {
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
