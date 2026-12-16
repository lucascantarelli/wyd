use super::*;
use crate::dominio::canonizacao::canonicalize_str;
use ed25519_dalek::{Signer, SigningKey};

const MANIFESTO: &str = r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8","min_version":"1.0.0","files":[{"path":"client/UI/tabela.bin","size":64,"sha256":"c1d8bb944d06dd641f1c13d75e1d4d0bbca3bf906a15264eeb0119c9ab8c810e"}]}"#;

fn par(seed: u8) -> (SigningKey, PublicKey) {
    let assinador = SigningKey::from_bytes(&[seed; 32]);
    let chave = PublicKey {
        key_id: format!("teste-{seed}"),
        hex: hexadecimal(assinador.verifying_key().as_bytes()),
    };
    (assinador, chave)
}

fn assinar(assinador: &SigningKey, manifesto: &str) -> String {
    let canonico = canonicalize_str(manifesto).expect("canonizar");
    hexadecimal(&assinador.sign(canonico.as_bytes()).to_bytes())
}

#[test]
fn aceita_assinatura_valida() {
    let (assinador, chave) = par(7);
    let sig = assinar(&assinador, MANIFESTO);
    assert_eq!(super::verificar(MANIFESTO, &sig, &chave), Ok(()));
}

#[test]
fn aceita_manifesto_reindentado() {
    let (assinador, chave) = par(7);
    let sig = assinar(&assinador, MANIFESTO);
    let indentado = MANIFESTO.replace(",", ",\n  ");
    assert_eq!(super::verificar(&indentado, &sig, &chave), Ok(()));
}

#[test]
fn recusa_assinatura_de_outra_chave() {
    let (assinador, _) = par(7);
    let (_, outra) = par(9);
    let sig = assinar(&assinador, MANIFESTO);
    assert!(matches!(
        super::verificar(MANIFESTO, &sig, &outra),
        Err(SignatureError::Invalid { .. })
    ));
}

#[test]
fn recusa_manifesto_alterado() {
    let (assinador, chave) = par(7);
    let sig = assinar(&assinador, MANIFESTO);
    let alterado = MANIFESTO.replace("\"1.0.0\"", "\"1.0.1\"");
    assert!(matches!(
        super::verificar(&alterado, &sig, &chave),
        Err(SignatureError::Invalid { .. })
    ));
}

#[test]
fn recusa_assinatura_fora_do_formato() {
    let (_, chave) = par(7);
    for sig in ["", "00", &"a".repeat(128).to_uppercase()] {
        assert!(matches!(
            super::verificar(MANIFESTO, sig, &chave),
            Err(SignatureError::SignatureEncoding(_))
        ));
    }
}

#[test]
fn recusa_chave_fora_do_formato() {
    let (assinador, _) = par(7);
    let sig = assinar(&assinador, MANIFESTO);
    let chave = PublicKey {
        key_id: "quebrada".to_string(),
        hex: "abc".to_string(),
    };
    assert!(matches!(
        super::verificar(MANIFESTO, &sig, &chave),
        Err(SignatureError::KeyEncoding(_))
    ));
    let ponto_invalido = PublicKey {
        key_id: "fora-da-curva".to_string(),
        // y = 2 em little-endian não é ponto da curva Ed25519.
        hex: format!("02{}", "00".repeat(31)),
    };
    assert!(matches!(
        super::verificar(MANIFESTO, &sig, &ponto_invalido),
        Err(SignatureError::PublicKey(_))
    ));
}

#[test]
fn trust_store_recusa_chave_desconhecida() {
    let (assinador, chave) = par(7);
    let sig = assinar(&assinador, MANIFESTO);
    let store = TrustStore::new([chave.clone()]);
    assert_eq!(
        store.verify("nao-existe", MANIFESTO, &sig),
        Err(SignatureError::UnknownKey("nao-existe".to_string()))
    );
    assert_eq!(store.keys().len(), 1);

    let (_, outra) = par(9);
    let duplicada = PublicKey {
        key_id: chave.key_id.clone(),
        hex: outra.hex,
    };
    let store = TrustStore::new([chave.clone(), duplicada]);
    assert_eq!(store.verify(&chave.key_id, MANIFESTO, &sig), Ok(()));
    assert_eq!(store.keys().len(), 2);
}

#[test]
fn ler_chave_aceita_com_e_sem_key_id() {
    // O mesmo parser serve à pública embutida e à privada do assinador.
    assert_eq!(
        ler_chave("  abc  "),
        Some(("default".to_string(), "abc".to_string()))
    );
    assert_eq!(
        ler_chave("launcher-2=aabb"),
        Some(("launcher-2".to_string(), "aabb".to_string()))
    );
    assert_eq!(ler_chave("   "), None);
}

#[test]
fn le_lista_de_rotacao_e_ignora_vazio() {
    let chaves = ler_chaves("antiga=aa, ; nova=bb;");
    assert_eq!(chaves.len(), 2);
    assert_eq!(chaves[0].key_id, "antiga");
    assert_eq!(chaves[1].key_id, "nova");
    assert!(ler_chaves("   ").is_empty());
}

#[test]
fn tolera_quebra_de_linha_nas_pontas() {
    let (assinador, chave) = par(7);
    let sig = format!("{}\n", assinar(&assinador, MANIFESTO));
    assert_eq!(super::verificar(MANIFESTO, &sig, &chave), Ok(()));
}
