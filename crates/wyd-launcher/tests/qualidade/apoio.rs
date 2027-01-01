//! Apoio comum das guardas do launcher, pureza de `modelo`/`dominio`/`aplicacao` e adaptadores (`L2`/`L4`/`L6`).

use std::fs;
use std::path::{Path, PathBuf};

/// Caminho de `caminho` relativo a `raiz`, para as guardas reportarem pelo nome.
pub(super) fn relativo(raiz: &Path, caminho: &Path) -> String {
    caminho
        .strip_prefix(raiz)
        .unwrap_or(caminho)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Fontes `.rs` sob `dir`, em ordem estável para as guardas reportarem pelo nome.
pub(super) fn arquivos_rust(dir: &Path) -> Vec<PathBuf> {
    let mut saida = Vec::new();
    let mut pendentes = vec![dir.to_path_buf()];
    while let Some(atual) = pendentes.pop() {
        for entrada in std::fs::read_dir(&atual).expect("ler diretório da camada") {
            let caminho = entrada.expect("entrada").path();
            if caminho.is_dir() {
                pendentes.push(caminho);
            } else if caminho.extension().is_some_and(|ext| ext == "rs") {
                saida.push(caminho);
            }
        }
    }
    saida.sort();
    saida
}

/// O que nenhuma camada sem driver pode usar: I/O, rede, processo, relógio, ambiente e fora.
const PROIBIDOS_COMUNS: [&str; 21] = [
    "std::fs",
    "std::net",
    "std::process",
    "std::env",
    "std::time",
    "std::thread",
    "reqwest",
    "File::",
    "OpenOptions",
    "TcpListener",
    "TcpStream",
    "UdpSocket",
    "Command::",
    "fs::",
    "env!",
    "include_str!",
    "include_bytes!",
    "crate::adaptador",
    "adaptador::",
    "crate::api",
    "api::",
];

/// Além do comum, `modelo` e `domínio` também não importam portas nem aplicação.
const PROIBIDOS_DE_MODELO_DOMINIO: [&str; 4] =
    ["crate::aplicacao", "aplicacao::", "crate::porta", "porta::"];

/// Varre as camadas indicadas; devolve quantos arquivos leu e as violações encontradas.
pub(super) fn violacoes_de_pureza(raiz: &Path, camadas: &[&str]) -> (usize, Vec<String>) {
    let mut violacoes = Vec::new();
    let mut visitados = 0_usize;
    for camada in camadas {
        let dir = raiz.join(camada);
        let arquivos = arquivos_rust(&dir);
        assert!(
            !arquivos.is_empty(),
            "esperava arquivos em src/{camada}, li 0"
        );
        for arquivo in arquivos {
            visitados += 1;
            let nome = relativo(raiz, &arquivo);
            let texto = std::fs::read_to_string(&arquivo).expect("ler fonte");
            for (numero, linha) in texto.lines().enumerate() {
                let codigo = linha.trim();
                // Comentários de documentação podem citar o que a camada não usa.
                if codigo.starts_with("//") {
                    continue;
                }
                let extras: &[&str] = if *camada == "aplicacao" {
                    &[]
                } else {
                    &PROIBIDOS_DE_MODELO_DOMINIO
                };
                for proibido in PROIBIDOS_COMUNS
                    .iter()
                    .copied()
                    .chain(extras.iter().copied())
                {
                    if codigo.contains(proibido) {
                        violacoes.push(format!("{nome}:{} usa `{proibido}`: {codigo}", numero + 1));
                    }
                }
            }
        }
    }
    (visitados, violacoes)
}

#[test]
fn modelo_dominio_e_aplicacao_nao_chamam_rede_arquivo_processo_ou_ambiente() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (visitados, violacoes) = violacoes_de_pureza(&raiz, &["modelo", "dominio", "aplicacao"]);
    assert!(
        violacoes.is_empty(),
        "camada pura com I/O ou importação proibida:\n{}",
        violacoes.join("\n")
    );
    assert!(
        visitados >= 15,
        "esperava os arquivos de modelo, domínio e aplicação, li {visitados}"
    );
}

#[test]
fn adaptadores_nao_decidem_confianca_nem_leem_ambiente() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/adaptador");
    let proibidos = [
        "std::env",
        "TrustStore",
        "canonicalize",
        "ed25519",
        "sha256_hex",
        "verificar_manifesto",
    ];
    let mut visitados = 0_usize;
    for arquivo in arquivos_rust(&raiz) {
        visitados += 1;
        let texto = fs::read_to_string(&arquivo).expect("ler fonte do adaptador");
        for (numero, linha) in texto.lines().enumerate() {
            let codigo = linha.trim();
            if codigo.starts_with("//") {
                continue;
            }
            for proibido in proibidos {
                assert!(
                    !codigo.contains(proibido),
                    "{}:{} usa `{proibido}`: {codigo}",
                    arquivo.display(),
                    numero + 1
                );
            }
        }
    }
    assert!(
        visitados >= 15,
        "esperava os adaptadores da L4, li {visitados} arquivos"
    );
}
