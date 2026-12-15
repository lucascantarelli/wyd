//! Paridade byte-exata do decodificador com o gerador de referência do legado.
//!
//! A fixture `fixtures/serverlist/golden-7662.bin` (7040 B) foi gerada por
//! gerador de referência do legado (`serverlist.mjs`, fora desta árvore) a partir de
//! `fixtures/serverlist/servers.txt` — endereços de teste próprios, não conteúdo do cliente. Ela é
//! versionada para que o CI confira o leiaute sem
//! a árvore ignorada `wyd-client/files/`, que a `LCLI-05` mantém fora da distribuição.
//!
//! Arte do cliente (`.wyt` de megabytes) não vira fixture: esses arquivos continuam na ferramenta
//! `cargo run --example paridade_cliente`.

use wyd_launcher::serverlist::{build, decode, filled, Entrada, BIN_SIZE};

const GOLDEN: &[u8] = include_bytes!("../fixtures/serverlist/golden-7662.bin");
const ENTRADA: &str = include_str!("../fixtures/serverlist/servers.txt");

#[test]
fn golden_do_gerador_de_referencia_tem_o_tamanho_do_formato() {
    assert_eq!(GOLDEN.len(), BIN_SIZE);
    // Célula obfuscada, não texto: o `serverlist.bin` soma a tabela do legado byte a byte.
    assert_ne!(&GOLDEN[..4], b"http");
}

#[test]
fn decodifica_o_golden_na_ordem_do_arquivo() {
    let grid = decode(GOLDEN).expect("golden decodifica");
    assert_eq!(
        filled(&grid),
        vec![
            "0 0 http://status.teste/serv00.htm".to_string(),
            "0 1 10.0.0.1".to_string(),
            "0 2 10.0.0.2".to_string(),
            "1 0 http://status2.teste/serv00.htm".to_string(),
            "1 1 10.0.0.3".to_string(),
            "2 5 canal-cinco.teste".to_string(),
        ]
    );
    assert!(grid[9][10].is_empty(), "célula não preenchida fica vazia");
}

#[test]
fn encoder_reproduz_o_golden_byte_a_byte() {
    let entradas: Vec<Entrada> = ENTRADA
        .lines()
        .filter(|linha| !linha.trim().is_empty() && !linha.starts_with('#'))
        .map(|linha| {
            let mut partes = linha.split_whitespace();
            Entrada {
                grupo: partes
                    .next()
                    .expect("grupo")
                    .parse()
                    .expect("grupo numérico"),
                canal: partes
                    .next()
                    .expect("canal")
                    .parse()
                    .expect("canal numérico"),
                endereco: partes.next().expect("endereço").to_string(),
            }
        })
        .collect();
    assert_eq!(entradas.len(), 6);
    assert_eq!(build(&entradas).expect("build").as_slice(), GOLDEN);
}
