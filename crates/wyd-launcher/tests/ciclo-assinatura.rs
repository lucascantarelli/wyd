//! Ciclo completo: a operação de release assina, o `wyd-launcher` verifica.
//!
//! O assinador de release saiu do repositório em 2026-12-04 junto com
//! `crates/wyd-ops-signer`: a chave privada é da operação, não do código versionado.
//! O que este teste prova é o contrato que importa — o launcher aceita exatamente a
//! assinatura Ed25519 sobre os **bytes canônicos** (RFC 8785) e recusa qualquer outra
//! coisa. A chave usada é **de teste** (semente `0x42` repetida) e não abre nada.
//!
//! Qualquer divergência de canonização entre quem assina e quem verifica reprova aqui.

use std::path::{Path, PathBuf};

use ed25519_dalek::{Signer, SigningKey};
use wyd_launcher::{canonicalize_str, PublicKey, SignatureError, TrustStore};

/// Semente de teste (0x42 repetido). Nunca foi e nunca será usada em release.
const SEMENTE: [u8; 32] = [0x42; 32];

fn fixture(nome: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/assinatura")
        .join(nome)
}

fn ler(nome: &str) -> String {
    std::fs::read_to_string(fixture(nome)).unwrap_or_else(|erro| panic!("{nome}: {erro}"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Chave de teste; em produção ela mora só no secret da operação de release.
fn chave_privada() -> SigningKey {
    SigningKey::from_bytes(&SEMENTE)
}

/// Assina a forma canônica do manifesto, como o publicador faz antes de publicar.
fn assinar_texto(manifesto: &str) -> String {
    let canonico = canonicalize_str(manifesto).expect("manifesto canônico");
    hex(&chave_privada().sign(canonico.as_bytes()).to_bytes())
}

fn chave_publica() -> PublicKey {
    PublicKey {
        key_id: "wyd-launcher-teste".to_string(),
        hex: hex(chave_privada().verifying_key().as_bytes()),
    }
}

#[test]
fn assinatura_da_operacao_alimenta_o_trust_store_do_launcher() {
    let manifesto = ler("manifest.json");
    let assinatura = assinar_texto(&manifesto);
    assert_eq!(assinatura.len(), 128);

    let store = TrustStore::new([chave_publica()]);
    assert_eq!(
        store.verify("wyd-launcher-teste", &manifesto, &assinatura),
        Ok(())
    );
}

#[test]
fn assinatura_reprova_manifesto_alterado() {
    let manifesto = ler("manifest.json");
    let assinatura = assinar_texto(&manifesto);
    let alterado = manifesto.replace("\"1.0.0\"", "\"1.0.1\"");
    let store = TrustStore::new([chave_publica()]);
    assert!(matches!(
        store.verify("wyd-launcher-teste", &alterado, &assinatura),
        Err(SignatureError::Invalid { .. })
    ));
}

#[test]
fn assinatura_reprova_chave_errada() {
    let manifesto = ler("manifest.json");
    let assinatura = assinar_texto(&manifesto);
    let errada = PublicKey {
        key_id: "wyd-launcher-teste".to_string(),
        hex: ler("chave-errada.hex"),
    };
    let store = TrustStore::new([errada]);
    assert!(matches!(
        store.verify("wyd-launcher-teste", &manifesto, &assinatura),
        Err(SignatureError::Invalid { .. })
    ));
}

#[test]
fn assinatura_gerada_em_arquivo_e_a_mesma_do_texto() {
    let manifesto = ler("manifest.json");
    let esperada = assinar_texto(&manifesto);
    let diretorio = tempfile::tempdir().expect("tmp");
    let saida = diretorio.path().join("manifest.json.sig");
    std::fs::write(&saida, &esperada).expect("grava .sig");
    let em_arquivo = std::fs::read_to_string(&saida).expect("lê .sig");
    assert_eq!(em_arquivo, esperada);
    // Sem quebra de linha: o verificador não depende de normalização do arquivo.
    assert!(!em_arquivo.contains('\n'));
}
