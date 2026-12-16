//! Guardas da camada pura (`L2`): modelo e domínio sem arquivo, rede, processo ou ambiente.
//!
//! A varredura lê os fontes versionados com `std::fs` (o teste é de fora da camada) e garante
//! que nenhum código de `src/modelo` ou `src/dominio` chama I/O ou rede. Os outros testes usam
//! dublês em memória para provar que as regras puras funcionam sem tocar no disco.

use std::path::{Path, PathBuf};

use wyd_launcher::dominio::integridade::{
    caminho_dentro_da_raiz, conferir, conferir_medicao, sha256_hex, IntegridadeError,
};
use wyd_launcher::dominio::lista_servidores::{
    canais_do_grid, channel_row_count, filled, validar_canal, ListaError,
};
use wyd_launcher::dominio::verificacao::{
    conferir_bytes, conferir_medicao as conferir_divergencia, Divergence,
};
use wyd_launcher::modelo::canal::SnInfo;
use wyd_launcher::modelo::manifesto::FileEntry;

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
fn modelo_e_dominio_nao_chamam_rede_arquivo_processo_ou_ambiente() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (visitados, violacoes) = violacoes_de_pureza(&raiz, &["modelo", "dominio"]);
    assert!(
        violacoes.is_empty(),
        "camada pura com I/O ou importação proibida:\n{}",
        violacoes.join("\n")
    );
    assert!(
        visitados >= 10,
        "esperava os arquivos de modelo e domínio, li {visitados}"
    );
}

fn arquivo(path: &str, bytes: &[u8]) -> FileEntry {
    FileEntry {
        path: path.to_string(),
        size: bytes.len() as u64,
        sha256: sha256_hex(bytes),
        url: None,
    }
}

#[test]
fn regras_puras_de_verificacao_e_integridade_usam_apenas_bytes() {
    let esperado = arquivo("client/a.bin", b"abc");

    assert_eq!(conferir_bytes(&esperado, Some(b"abc")), None);
    assert_eq!(
        conferir_bytes(&esperado, None),
        Some(Divergence::Missing {
            path: "client/a.bin".to_string(),
        })
    );
    assert_eq!(
        conferir_bytes(&esperado, Some(b"ab")),
        Some(Divergence::Size {
            path: "client/a.bin".to_string(),
            expected: 3,
            actual: 2,
        })
    );
    assert_eq!(
        conferir_bytes(&esperado, Some(b"abd")),
        Some(Divergence::Hash {
            path: "client/a.bin".to_string(),
            expected: sha256_hex(b"abc"),
            actual: sha256_hex(b"abd"),
        })
    );

    // A integridade confere tamanho antes do hash; os dois erros são distintos.
    assert_eq!(conferir(&esperado, b"abc"), None);
    assert_eq!(conferir_medicao(&esperado, 3, &sha256_hex(b"abc")), None);
    assert_eq!(
        conferir_divergencia(&esperado, 2, &sha256_hex(b"abc")),
        Some(Divergence::Size {
            path: "client/a.bin".to_string(),
            expected: 3,
            actual: 2,
        })
    );
    assert_eq!(
        conferir(&esperado, b"ab"),
        Some(IntegridadeError::Size {
            esperado: 3,
            obtido: 2,
        })
    );
    assert_eq!(
        conferir(&esperado, b"abd"),
        Some(IntegridadeError::Hash {
            esperado: sha256_hex(b"abc"),
            obtido: sha256_hex(b"abd"),
        })
    );

    for valido in ["client/a.bin", "./client/a.bin", "a"] {
        assert!(caminho_dentro_da_raiz(valido), "aceitou recusar {valido}");
    }
    for invalido in ["", "../fora", "/absoluto", "a/../../b"] {
        assert!(
            !caminho_dentro_da_raiz(invalido),
            "aceitou caminho fora da raiz: {invalido}"
        );
    }
}

#[test]
fn regras_puras_de_canais_operam_so_na_grade_em_memoria() {
    assert_eq!(validar_canal(0, 1), Ok(()));
    assert_eq!(
        validar_canal(0, 0),
        Err(ListaError::CelulaDeStatus { grupo: 0 })
    );
    assert_eq!(
        validar_canal(10, 1),
        Err(ListaError::GrupoForaDoIntervalo { grupo: 10 })
    );
    assert_eq!(
        validar_canal(0, 11),
        Err(ListaError::CanalForaDoIntervalo { canal: 11 })
    );

    let mut grade = vec![vec![String::new(); 3]; 2];
    grade[0][0] = "http://status.teste/serv00.htm".to_string();
    grade[0][1] = "127.0.0.1".to_string();
    grade[1][2] = "127.0.0.2".to_string();

    let canais = canais_do_grid(&grade);
    assert_eq!(canais.len(), 2);
    assert_eq!(
        (
            canais[0].grupo,
            canais[0].canal,
            canais[0].endereco.as_str()
        ),
        (0, 1, "127.0.0.1")
    );
    assert_eq!(
        (
            canais[1].grupo,
            canais[1].canal,
            canais[1].endereco.as_str()
        ),
        (1, 2, "127.0.0.2")
    );
    assert_eq!(
        filled(&grade),
        vec![
            "0 0 http://status.teste/serv00.htm".to_string(),
            "0 1 127.0.0.1".to_string(),
            "1 2 127.0.0.2".to_string(),
        ]
    );
    assert!(canais_do_grid(&[]).is_empty());

    let sn = SnInfo {
        first_byte: 0xd6,
        names: Vec::new(),
        counters: vec![3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    };
    assert_eq!(channel_row_count(&sn), 2);
    for (contador, esperado) in [(0, 0), (-5, 0), (1, 0), (2, 1)] {
        let sn = SnInfo {
            first_byte: 0xd6,
            names: Vec::new(),
            counters: vec![contador],
        };
        assert_eq!(channel_row_count(&sn), esperado);
    }
    let vazio = SnInfo {
        first_byte: 0xd6,
        names: Vec::new(),
        counters: Vec::new(),
    };
    assert_eq!(channel_row_count(&vazio), 0);
}
