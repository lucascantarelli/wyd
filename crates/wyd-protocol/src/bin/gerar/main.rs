//! Comando de geração das tabelas `Opcode` e `KEY_TABLE` (versão 7662).
//!
//! Leitura e escrita de arquivo ficam confinadas neste comando (`src/bin/gerar/`);
//! a biblioteca continua pura e sem IO. A entrada versionada vive em
//! `entrada/7662/` e a saída em `src/gerado/`.
//!
//! Uso:
//! - `cargo run -p wyd-protocol --bin wyd-protocol-gerar` gera os arquivos;
//! - `cargo run -p wyd-protocol --bin wyd-protocol-gerar -- --verificar` compara
//!   a saída calculada com os arquivos versionados e devolve erro se houver diff.

mod entrada;
mod render;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

struct Opcoes {
    verificar: bool,
    raiz: PathBuf,
}

enum Falha {
    Diff(String),
    Erro(String),
}

fn main() -> ExitCode {
    let opcoes = match ler_opcoes(env::args().skip(1)) {
        Ok(opcoes) => opcoes,
        Err(mensagem) => {
            eprintln!("erro: {mensagem}");
            eprintln!("uso: wyd-protocol-gerar [--verificar] [--raiz <dir>]");
            return ExitCode::from(2);
        }
    };
    match executar(&opcoes) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Falha::Diff(mensagem)) => {
            eprint!("{mensagem}");
            ExitCode::from(1)
        }
        Err(Falha::Erro(mensagem)) => {
            eprintln!("erro: {mensagem}");
            ExitCode::from(2)
        }
    }
}

fn ler_opcoes<I>(argumentos: I) -> Result<Opcoes, String>
where
    I: IntoIterator<Item = String>,
{
    let mut verificar = false;
    let mut raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut argumentos = argumentos.into_iter();
    while let Some(argumento) = argumentos.next() {
        match argumento.as_str() {
            "--verificar" => verificar = true,
            "--raiz" => {
                let valor = argumentos
                    .next()
                    .ok_or_else(|| "`--raiz` exige um diretório".to_string())?;
                raiz = PathBuf::from(valor);
            }
            outro => return Err(format!("argumento desconhecido `{outro}`")),
        }
    }
    Ok(Opcoes { verificar, raiz })
}

fn executar(opcoes: &Opcoes) -> Result<(), Falha> {
    let tabelas = entrada::carregar(&opcoes.raiz).map_err(Falha::Erro)?;
    let gerados = [
        (
            "src/gerado/opcodes.rs",
            render::gerar_opcodes(&tabelas.opcodes),
        ),
        (
            "src/gerado/palavras.rs",
            render::gerar_palavras(&tabelas.palavras),
        ),
    ];

    if opcoes.verificar {
        let mut diferencas = String::new();
        for (relativo, esperado) in &gerados {
            let caminho = opcoes.raiz.join(relativo);
            match fs::read_to_string(&caminho) {
                Ok(real) => {
                    if real != *esperado {
                        diferencas.push_str(&comparar(&caminho, esperado, &real));
                    }
                }
                Err(erro) => {
                    diferencas.push_str(&format!(
                        "{}: não lê o arquivo: {erro}\n",
                        caminho.display()
                    ));
                }
            }
        }
        if diferencas.is_empty() {
            println!("sem diff nas tabelas geradas (versão {})", entrada::VERSAO);
            Ok(())
        } else {
            Err(Falha::Diff(diferencas))
        }
    } else {
        let destino = opcoes.raiz.join("src/gerado");
        fs::create_dir_all(&destino)
            .map_err(|erro| Falha::Erro(format!("cria {}: {erro}", destino.display())))?;
        for (relativo, conteudo) in &gerados {
            let caminho = opcoes.raiz.join(relativo);
            fs::write(&caminho, conteudo)
                .map_err(|erro| Falha::Erro(format!("grava {}: {erro}", caminho.display())))?;
            println!("gerado {relativo}");
        }
        Ok(())
    }
}

fn comparar(caminho: &Path, esperado: &str, real: &str) -> String {
    let esperadas: Vec<&str> = esperado.lines().collect();
    let reais: Vec<&str> = real.lines().collect();
    let total = esperadas.len().max(reais.len());
    let mut saida = format!("diff em {}:\n", caminho.display());
    let mut mostradas = 0;
    for indice in 0..total {
        let esperada = esperadas.get(indice).copied().unwrap_or("<fim>");
        let encontrada = reais.get(indice).copied().unwrap_or("<fim>");
        if esperada == encontrada {
            continue;
        }
        saida.push_str(&format!(
            "  linha {}:\n    - {esperada}\n    + {encontrada}\n",
            indice + 1
        ));
        mostradas += 1;
        if mostradas == 20 {
            saida.push_str("  ... (mais diferenças omitidas)\n");
            break;
        }
    }
    saida
}
