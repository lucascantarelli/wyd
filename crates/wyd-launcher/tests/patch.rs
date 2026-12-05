//! Aplicação do patch — `RF-LCH-003`/`RF-LCH-004` (`WYDLCH-F1`).
//!
//! Cada teste monta a fonte e a raiz num diretório temporário próprio; nenhum depende do
//! estado deixado por outro. O manifesto é derivado dos bytes reais, e o patch corrompido é
//! produzido declarando um `sha256` que não corresponde ao conteúdo.

use std::fs;
use std::path::{Path, PathBuf};

use wyd_launcher::manifest::{FileEntry, Manifest};
use wyd_launcher::{aplicar, sha256_hex, FonteDeDiretorio, PatchError};

const BUILD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn escrever(raiz: &Path, relativo: &str, bytes: &[u8]) {
    let caminho = raiz.join(relativo);
    fs::create_dir_all(caminho.parent().expect("pai")).expect("criar diretório");
    fs::write(caminho, bytes).expect("escrever fixture");
}

/// Manifesto com os hashes e tamanhos reais de `entradas`.
fn manifesto(entradas: &[(&str, &[u8])]) -> Manifest {
    let arquivos: Vec<String> = entradas
        .iter()
        .map(|(path, bytes)| {
            format!(
                r#"{{"path":"{path}","size":{},"sha256":"{}"}}"#,
                bytes.len(),
                sha256_hex(bytes)
            )
        })
        .collect();
    let json = format!(
        r#"{{"schema":1,"channel":"stable","version":"1.0.0","client_build":"{BUILD}","min_version":"0.9.0","files":[{}]}}"#,
        arquivos.join(",")
    );
    Manifest::from_json(&json).expect("manifesto válido")
}

/// Manifesto em que `path` declara um hash que não corresponde ao conteúdo.
fn manifesto_corrompido(path: &str, bytes: &[u8]) -> Manifest {
    let json = format!(
        r#"{{"schema":1,"channel":"stable","version":"1.0.0","client_build":"{BUILD}","min_version":"0.9.0","files":[{{"path":"{path}","size":{},"sha256":"{}"}}]}}"#,
        bytes.len(),
        "b".repeat(64)
    );
    Manifest::from_json(&json).expect("forma válida")
}

fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().expect("temporário");
    let pacote = dir.path().join("pacote");
    let raiz = dir.path().join("cliente");
    fs::create_dir_all(&raiz).expect("criar raiz");
    (dir, pacote, raiz)
}

#[test]
fn patch_valido_aplica_e_nao_deixa_backup() {
    let (_dir, pacote, raiz) = fixture();
    escrever(&pacote, "client/UI/tabela.bin", b"conteudo novo");
    escrever(&pacote, "client/Config.bin", b"cfg");
    let manifesto = manifesto(&[
        ("client/UI/tabela.bin", b"conteudo novo"),
        ("client/Config.bin", b"cfg"),
    ]);

    let mut fonte = FonteDeDiretorio::new(&pacote);
    let aplicado = aplicar(&manifesto, &mut fonte, &raiz).expect("aplicar");

    assert_eq!(
        aplicado.caminhos,
        vec![
            "client/UI/tabela.bin".to_string(),
            "client/Config.bin".to_string()
        ]
    );
    assert_eq!(
        fs::read(raiz.join("client/UI/tabela.bin")).expect("ler"),
        b"conteudo novo"
    );
    assert!(raiz.join("client/Config.bin").exists());
    assert!(!raiz.join("client/Config.bin.wyd-bak").exists());
    assert!(!raiz.join("client/UI/tabela.bin.wyd-bak").exists());
}

#[test]
fn patch_corrompido_e_recusado_sem_escrever() {
    let (_dir, pacote, raiz) = fixture();
    escrever(&pacote, "client/UI/tabela.bin", b"adulterado");
    let manifesto = manifesto_corrompido("client/UI/tabela.bin", b"adulterado");

    let mut fonte = FonteDeDiretorio::new(&pacote);
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");

    assert!(matches!(erro, PatchError::Hash { .. }), "erro: {erro}");
    assert!(!raiz.join("client/UI/tabela.bin").exists());
    assert!(!raiz.join("client/UI").exists());
}

#[test]
fn falha_no_meio_do_commit_restaura_o_arquivo_anterior() {
    let (_dir, pacote, raiz) = fixture();
    escrever(&pacote, "client/a.bin", b"versao nova");
    escrever(&pacote, "bloqueio/b.bin", b"nao aplica");
    escrever(&raiz, "client/a.bin", b"versao antiga");
    // `bloqueio` é arquivo, não diretório: `create_dir_all` falha no segundo item.
    fs::write(raiz.join("bloqueio"), b"arquivo no lugar do diretorio").expect("criar bloqueio");
    let manifesto = manifesto(&[
        ("client/a.bin", b"versao nova"),
        ("bloqueio/b.bin", b"nao aplica"),
    ]);

    let mut fonte = FonteDeDiretorio::new(&pacote);
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("falhar no segundo");

    assert!(matches!(erro, PatchError::Destino { .. }), "erro: {erro}");
    assert_eq!(
        fs::read(raiz.join("client/a.bin")).expect("ler"),
        b"versao antiga"
    );
    assert!(!raiz.join("client/a.bin.wyd-bak").exists());
    assert_eq!(
        fs::read(raiz.join("bloqueio")).expect("ler bloqueio"),
        b"arquivo no lugar do diretorio"
    );
}

#[test]
fn caminho_fora_da_raiz_e_recusado() {
    let (_dir, pacote, raiz) = fixture();
    // A fonte entrega os bytes; quem recusa o caminho é a aplicação, não a leitura.
    escrever(&pacote, "../fora.bin", b"fora");
    let manifesto = Manifest {
        schema: 1,
        channel: "stable".to_string(),
        version: "1.0.0".to_string(),
        client_build: BUILD.to_string(),
        min_version: "0.9.0".to_string(),
        files: vec![FileEntry {
            path: "../fora.bin".to_string(),
            size: 1,
            sha256: sha256_hex(b"x"),
            url: None,
        }],
        key_id: None,
        published_at: None,
    };

    let mut fonte = FonteDeDiretorio::new(&pacote);
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");

    assert!(
        matches!(erro, PatchError::ForaDaRaiz { .. }),
        "erro: {erro}"
    );
    // O arquivo fora da raiz continua com os bytes da fonte: nada foi aplicado nele.
    assert_eq!(
        fs::read(_dir.path().join("fora.bin")).expect("ler"),
        b"fora"
    );
}
