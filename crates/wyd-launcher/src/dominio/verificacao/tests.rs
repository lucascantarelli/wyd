use super::*;
use crate::modelo::manifesto::Manifest;

const HASH: &str = "26a6140b9a31258b018e17c53ca47df17c532e3ae362d73ba6c764d38686a81f";

fn manifesto(files: &str) -> String {
    format!(
        r#"{{"schema":1,"channel":"stable","version":"1.0.0","client_build":"{HASH}","min_version":"1.0.0","files":[{files}]}}"#
    )
}

fn arquivo(path: &str, sha256: &str) -> String {
    // O caminho entra escapado: uma barra invertida literal no JSON é `\\`, não `\`.
    let path = serde_json::to_string(path).expect("escapar caminho");
    format!(r#"{{"path":{path},"size":1,"sha256":"{sha256}"}}"#)
}

#[test]
fn aceita_manifesto_valido() {
    let texto = manifesto(&arquivo("client/UI/strdef.bin", HASH));
    let lido = Manifest::from_json(&texto).expect("manifesto válido");
    assert_eq!(lido.files.len(), 1);
}

#[test]
fn recusa_schema_desconhecido() {
    let texto = manifesto(&arquivo("a.bin", HASH)).replace("\"schema\":1", "\"schema\":2");
    assert_eq!(Manifest::from_json(&texto), Err(ManifestError::Schema(2)));
}

#[test]
fn recusa_caminho_que_escapa_da_raiz() {
    for caminho in [
        "",
        ".",
        "../fora.bin",
        "/absoluto.bin",
        "C:/windows.bin",
        "a\\b.bin",
        "a//b.bin",
        "a/./b.bin",
        "a/../b.bin",
        "a/",
    ] {
        let texto = manifesto(&arquivo(caminho, HASH));
        assert!(
            matches!(Manifest::from_json(&texto), Err(ManifestError::Path(_))),
            "aceitou {caminho}"
        );
    }
}

#[test]
fn recusa_caminho_repetido() {
    let texto = manifesto(&format!(
        "{},{}",
        arquivo("a.bin", HASH),
        arquivo("a.bin", HASH)
    ));
    assert_eq!(
        Manifest::from_json(&texto),
        Err(ManifestError::DuplicatePath("a.bin".to_string()))
    );
}

#[test]
fn recusa_hash_fora_do_formato() {
    for hash in ["abc", &HASH.to_uppercase(), &HASH[..63]] {
        let texto = manifesto(&arquivo("a.bin", hash));
        assert!(
            matches!(
                Manifest::from_json(&texto),
                Err(ManifestError::Sha256 { .. })
            ),
            "aceitou {hash}"
        );
    }
    let texto = manifesto(&arquivo("a.bin", HASH)).replacen(HASH, "abc", 1);
    assert!(matches!(
        Manifest::from_json(&texto),
        Err(ManifestError::ClientBuild(_))
    ));
}

#[test]
fn recusa_manifesto_sem_arquivos() {
    assert_eq!(
        Manifest::from_json(&manifesto("")),
        Err(ManifestError::NoFiles)
    );
}

#[test]
fn recusa_url_que_nao_e_https() {
    let texto = manifesto(&format!(
        r#"{{"path":"a.bin","size":1,"sha256":"{HASH}","url":"http://x"}}"#
    ));
    assert!(matches!(
        Manifest::from_json(&texto),
        Err(ManifestError::Url(_))
    ));
}

#[test]
fn recusa_versao_fora_do_semver() {
    for campo in ["version", "min_version"] {
        for versao in ["1.0", "1.0.0.0", "v1.0.0", "1.0.x"] {
            let texto = manifesto(&arquivo("a.bin", HASH)).replace(
                &format!("\"{campo}\":\"1.0.0\""),
                &format!("\"{campo}\":\"{versao}\""),
            );
            assert!(
                matches!(
                    Manifest::from_json(&texto),
                    Err(ManifestError::Semver { campo: nome, .. }) if nome == campo
                ),
                "aceitou {versao} em {campo}"
            );
        }
        let vazio = manifesto(&arquivo("a.bin", HASH)).replace(
            &format!("\"{campo}\":\"1.0.0\""),
            &format!("\"{campo}\":\"   \""),
        );
        assert_eq!(
            Manifest::from_json(&vazio),
            Err(ManifestError::Empty(campo))
        );
    }
}

#[test]
fn recusa_campo_desconhecido() {
    let texto =
        manifesto(&arquivo("a.bin", HASH)).replace("{\"schema\":1", "{\"extra\":1,\"schema\":1");
    assert!(matches!(
        Manifest::from_json(&texto),
        Err(ManifestError::Json(_))
    ));
    let arquivo_com_extra =
        format!(r#"{{"path":"a.bin","size":1,"sha256":"{HASH}","extra":true}}"#);
    assert!(matches!(
        Manifest::from_json(&manifesto(&arquivo_com_extra)),
        Err(ManifestError::Json(_))
    ));
}

#[test]
fn reconhece_semver() {
    assert!(is_semver("1.0.0"));
    assert!(is_semver("10.20.30"));
    assert!(!is_semver(""));
    assert!(!is_semver("1.0"));
    assert!(!is_semver("1..0"));
    assert!(!is_semver("1.0.0-rc1"));
}

#[test]
fn reconhece_sha256_canonico() {
    assert!(is_sha256(HASH));
    assert!(!is_sha256(&HASH.to_uppercase()));
    assert!(!is_sha256(&HASH[..63]));
    assert!(!is_sha256(""));
}
