//! Patch com dublê da porta `Fonte`: recusa de fonte/tamanho e rollback do commit.

use std::fs;
use std::io;
use std::path::Path;

use wyd_launcher::manifest::{FileEntry, Manifest};
use wyd_launcher::{aplicar, sha256_hex, Fonte, PatchError};

const BUILD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn manifesto_de(arquivos: &[(&str, &[u8])]) -> Manifest {
    Manifest {
        schema: 1,
        channel: "stable".to_string(),
        version: "1.0.0".to_string(),
        client_build: BUILD.to_string(),
        min_version: "0.9.0".to_string(),
        files: arquivos
            .iter()
            .map(|(path, bytes)| FileEntry {
                path: (*path).to_string(),
                size: bytes.len() as u64,
                sha256: sha256_hex(bytes),
                url: None,
            })
            .collect(),
        key_id: None,
        published_at: None,
    }
}

struct FonteDuble {
    arquivos: Vec<(String, Vec<u8>)>,
    falhar_em: Option<&'static str>,
}

impl FonteDuble {
    fn com(arquivos: &[(&str, &[u8])]) -> Self {
        Self {
            arquivos: arquivos
                .iter()
                .map(|(path, bytes)| ((*path).to_string(), bytes.to_vec()))
                .collect(),
            falhar_em: None,
        }
    }

    fn falhando_em(arquivos: &[(&str, &[u8])], path: &'static str) -> Self {
        Self {
            falhar_em: Some(path),
            ..Self::com(arquivos)
        }
    }
}

impl Fonte for FonteDuble {
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>> {
        if self.falhar_em == Some(arquivo.path.as_str()) {
            return Err(io::Error::other("falha simulada"));
        }
        self.arquivos
            .iter()
            .find(|(path, _)| path == &arquivo.path)
            .map(|(_, bytes)| bytes.clone())
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, arquivo.path.clone()))
    }
}

fn raiz(tag: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().expect("temporário");
    let raiz = dir.path().join(tag);
    fs::create_dir_all(&raiz).expect("raiz");
    (dir, raiz)
}

fn sobras(raiz: &Path) -> Vec<String> {
    fn visitar(base: &Path, dir: &Path, restos: &mut Vec<String>) {
        for entrada in fs::read_dir(dir).expect("lê diretório") {
            let caminho = entrada.expect("entrada").path();
            if caminho.is_dir() {
                visitar(base, &caminho, restos);
            } else if let Some(nome) = caminho.file_name().and_then(|nome| nome.to_str()) {
                if nome.ends_with(".wyd-bak") || nome.ends_with(".wyd-tmp") {
                    let relativo = caminho.strip_prefix(base).unwrap_or(&caminho);
                    restos.push(relativo.display().to_string());
                }
            }
        }
    }
    let mut restos = Vec::new();
    visitar(raiz, raiz, &mut restos);
    restos.sort();
    restos
}

fn escrever(raiz: &Path, relativo: &str, bytes: &[u8]) {
    let caminho = raiz.join(relativo);
    fs::create_dir_all(caminho.parent().expect("pai")).expect("diretório");
    fs::write(caminho, bytes).expect("arquivo");
}

#[test]
fn falha_da_fonte_e_recusada_antes_de_escrever() {
    let (_dir, raiz) = raiz("falha-fonte");
    let entradas: &[(&str, &[u8])] = &[("client/a.bin", b"novo"), ("client/b.bin", b"b")];
    let manifesto = manifesto_de(entradas);
    let mut fonte = FonteDuble::falhando_em(entradas, "client/b.bin");

    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");
    assert!(
        matches!(&erro, PatchError::Fonte { path, .. } if path == "client/b.bin"),
        "erro: {erro}"
    );
    assert!(!raiz.join("client").exists(), "nada deveria ser escrito");
}

#[test]
fn tamanho_divergente_e_recusado_como_size() {
    let (_dir, raiz) = raiz("tamanho");
    let mut manifesto = manifesto_de(&[("client/a.bin", b"abcd")]);
    manifesto.files[0].size = 5;
    let mut fonte = FonteDuble::com(&[("client/a.bin", b"abcd")]);

    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");
    assert!(
        matches!(
            erro,
            PatchError::Size {
                expected: 5,
                actual: 4,
                ..
            }
        ),
        "erro: {erro}"
    );
    assert!(!raiz.join("client").exists(), "nada deveria ser escrito");
}

#[test]
fn rollback_remove_arquivo_novo_e_restaura_anterior() {
    let (_dir, raiz) = raiz("rollback");
    escrever(&raiz, "client/a.bin", b"antiga");
    fs::write(raiz.join("bloqueio"), b"arquivo no lugar do diretorio").expect("bloqueio");
    let entradas: &[(&str, &[u8])] = &[
        ("client/a.bin", b"nova"),
        ("client/novo.bin", b"criado"),
        ("bloqueio/b.bin", b"falha"),
    ];
    let manifesto = manifesto_de(entradas);
    let mut fonte = FonteDuble::com(entradas);

    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("falhar no terceiro");
    assert!(matches!(erro, PatchError::Destino { .. }), "erro: {erro}");
    assert_eq!(
        fs::read(raiz.join("client/a.bin")).expect("lê a.bin"),
        b"antiga"
    );
    assert!(!raiz.join("client/novo.bin").exists());
    let restos = sobras(&raiz);
    assert!(
        restos.is_empty(),
        "sobraram temporários/backups: {restos:?}"
    );
    assert_eq!(
        fs::read(raiz.join("bloqueio")).expect("lê bloqueio"),
        b"arquivo no lugar do diretorio"
    );
}
