//! Paridade com os arquivos reais do cliente 7662, fora do `cargo test`.
//!
//! `wyd-client/files/client/` é ignorado pelo git e não existe no CI. Um teste `#[ignore]` para
//! essa paridade nunca roda no aceite; por isso ela é ferramenta executável, com saída e código de
//! erro próprios, e o gate reprova `#[ignore]` em qualquer crate (`WYDLCH-F3`).
//!
//! Uso: `cargo run --example paridade_cliente`.

use std::path::{Path, PathBuf};

use wyd_launcher::serverlist::{decode, filled, BIN_SIZE};
use wyd_launcher::wyt::decode as decode_wyt;

const ARQUIVOS_WYT: [&str; 3] = [
    "NUI/ServerList.wyt",
    "NUI/ccmode.wyt",
    "UI/PCK_Background.wyt",
];

fn base_do_cliente() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wyd-client/files/client")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = base_do_cliente();
    if !base.is_dir() {
        return Err(format!(
            "cliente ausente em {}; copie a build 7662 para wyd-client/files/client",
            base.display()
        )
        .into());
    }

    let bin = std::fs::read(base.join("serverlist.bin"))?;
    if bin.len() != BIN_SIZE {
        return Err(format!(
            "serverlist.bin com {} byte(s), esperado {BIN_SIZE}",
            bin.len()
        )
        .into());
    }
    let grid = decode(&bin)?;
    let linhas = filled(&grid);
    println!(
        "serverlist.bin: {} byte(s), {} célula(s) preenchida(s)",
        bin.len(),
        linhas.len()
    );
    for linha in &linhas {
        println!("  {linha}");
    }
    if linhas.is_empty() {
        return Err("serverlist.bin sem célula preenchida".into());
    }

    let mut decodificados = 0usize;
    for entrada in ARQUIVOS_WYT {
        let caminho = base.join(entrada);
        if !caminho.is_file() {
            println!("  {entrada}: ausente");
            continue;
        }
        let wyt = decode_wyt(&std::fs::read(&caminho)?)?;
        println!(
            "  {entrada}: {}x{} {}bpp, {} byte(s) de pixel",
            wyt.largura,
            wyt.altura,
            wyt.bpp,
            wyt.pixels.len()
        );
        decodificados += 1;
    }
    if decodificados == 0 {
        return Err(format!("nenhum `.wyt` do cliente encontrado em {}", base.display()).into());
    }

    println!("paridade: {decodificados} `.wyt` e `serverlist.bin` decodificados");
    Ok(())
}
