//! Leitura e validação da entrada versionada do gerador (versão 7662).
//!
//! Os arquivos de `entrada/7662/` são texto puro, sem dependência externa:
//! `opcodes.tsv` guarda constante, variante, valor de fio, fluxos e observação;
//! fluxos e observação são colunas opcionais (o arquivo não depende de tab final).
//! `palavras.txt` guarda os bytes de `pKeyWord`.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub(super) const VERSAO: &str = "7662";

const FLUXOS_VALIDOS: [&str; 7] = [
    "Game2Client",
    "Client2Game",
    "Db2Game",
    "Game2Db",
    "Db2Np",
    "Np2Db",
    "New",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct OpcodeEntrada {
    pub(super) constante: String,
    pub(super) variante: String,
    pub(super) wire: u16,
    pub(super) fluxos: Vec<String>,
    pub(super) observacao: Vec<String>,
}

pub(super) struct Tabelas {
    pub(super) opcodes: Vec<OpcodeEntrada>,
    pub(super) palavras: Vec<u8>,
}

pub(super) fn carregar(raiz: &Path) -> Result<Tabelas, String> {
    let diretorio = raiz.join("entrada").join(VERSAO);
    let opcodes = ler_opcodes(&diretorio.join("opcodes.tsv"))?;
    let palavras = ler_palavras(&diretorio.join("palavras.txt"))?;
    Ok(Tabelas { opcodes, palavras })
}

fn validar_cabecalho(caminho: &Path, texto: &str) -> Result<(), String> {
    let versao = texto
        .lines()
        .find_map(|linha| linha.strip_prefix("# versao "))
        .map(str::trim);
    match versao {
        Some(versao) if versao == VERSAO => Ok(()),
        Some(versao) => Err(format!(
            "{}: versão `{versao}` não suportada; esperado `{VERSAO}`",
            caminho.display()
        )),
        None => Err(format!(
            "{}: falta o cabeçalho `# versao {VERSAO}`",
            caminho.display()
        )),
    }
}

fn ler_opcodes(caminho: &Path) -> Result<Vec<OpcodeEntrada>, String> {
    let texto =
        fs::read_to_string(caminho).map_err(|erro| format!("lê {}: {erro}", caminho.display()))?;
    validar_cabecalho(caminho, &texto)?;
    let mut opcodes = Vec::new();
    let mut variantes = HashSet::new();
    let mut wires = HashSet::new();
    for (indice, bruta) in texto.lines().enumerate() {
        let linha = bruta.strip_suffix('\r').unwrap_or(bruta);
        if linha.trim().is_empty() || linha.trim_start().starts_with('#') {
            continue;
        }
        let numero = indice + 1;
        let campos: Vec<&str> = linha.split('\t').collect();
        if !(3..=5).contains(&campos.len()) {
            return Err(format!(
                "{}:{numero}: esperado de 3 a 5 colunas separadas por tab, achou {}",
                caminho.display(),
                campos.len()
            ));
        }
        let constante = campos[0].trim().to_string();
        if !constante.starts_with("_MSG_") {
            return Err(format!(
                "{}:{numero}: constante `{constante}` não começa com `_MSG_`",
                caminho.display()
            ));
        }
        let variante = campos[1].trim().to_string();
        validar_variante(&variante)
            .map_err(|erro| format!("{}:{numero}: {erro}", caminho.display()))?;
        if !variantes.insert(variante.clone()) {
            return Err(format!(
                "{}:{numero}: variante duplicada `{variante}`",
                caminho.display()
            ));
        }
        let wire = parse_wire(campos[2].trim())
            .map_err(|erro| format!("{}:{numero}: {erro}", caminho.display()))?;
        if !wires.insert(wire) {
            return Err(format!(
                "{}:{numero}: valor de fio duplicado `{wire:#06x}`",
                caminho.display()
            ));
        }
        let fluxos = match campos.get(3) {
            Some(coluna) => parse_fluxos(coluna.trim())
                .map_err(|erro| format!("{}:{numero}: {erro}", caminho.display()))?,
            None => Vec::new(),
        };
        let observacao = match campos.get(4) {
            Some(coluna) if !coluna.is_empty() => coluna.split("\\n").map(str::to_string).collect(),
            _ => Vec::new(),
        };
        opcodes.push(OpcodeEntrada {
            constante,
            variante,
            wire,
            fluxos,
            observacao,
        });
    }
    if opcodes.is_empty() {
        return Err(format!("{}: nenhum opcode na entrada", caminho.display()));
    }
    Ok(opcodes)
}

fn validar_variante(variante: &str) -> Result<(), String> {
    if variante.is_empty()
        || !variante
            .chars()
            .enumerate()
            .all(|(indice, caractere)| caracteres_validos(indice, caractere))
    {
        return Err(format!("variante inválida `{variante}`"));
    }
    Ok(())
}

fn caracteres_validos(indice: usize, caractere: char) -> bool {
    if indice == 0 {
        caractere.is_ascii_alphabetic() || caractere == '_'
    } else {
        caractere.is_ascii_alphanumeric() || caractere == '_'
    }
}

fn parse_wire(valor: &str) -> Result<u16, String> {
    let hex = valor
        .strip_prefix("0x")
        .or_else(|| valor.strip_prefix("0X"))
        .ok_or_else(|| format!("wire `{valor}` deve começar com `0x`"))?;
    let wire = u16::from_str_radix(hex, 16)
        .map_err(|_| format!("wire `{valor}` não é hexadecimal de 16 bits"))?;
    if hex.len() != 4 {
        return Err(format!("wire `{valor}` deve ter 4 dígitos hexadecimais"));
    }
    Ok(wire)
}

fn parse_fluxos(valor: &str) -> Result<Vec<String>, String> {
    if valor.is_empty() {
        return Ok(Vec::new());
    }
    let mut fluxos = Vec::new();
    for fluxo in valor.split(',').map(str::trim) {
        if !FLUXOS_VALIDOS.contains(&fluxo) {
            return Err(format!("fluxo desconhecido `{fluxo}`"));
        }
        if fluxos.iter().any(|existente| existente == fluxo) {
            return Err(format!("fluxo duplicado `{fluxo}`"));
        }
        fluxos.push(fluxo.to_string());
    }
    Ok(fluxos)
}

fn ler_palavras(caminho: &Path) -> Result<Vec<u8>, String> {
    let texto =
        fs::read_to_string(caminho).map_err(|erro| format!("lê {}: {erro}", caminho.display()))?;
    validar_cabecalho(caminho, &texto)?;
    let mut palavras = Vec::new();
    for (indice, bruta) in texto.lines().enumerate() {
        let linha = bruta.strip_suffix('\r').unwrap_or(bruta);
        if linha.trim().is_empty() || linha.trim_start().starts_with('#') {
            continue;
        }
        for token in linha.split_whitespace() {
            let hex = token
                .strip_prefix("0x")
                .or_else(|| token.strip_prefix("0X"))
                .unwrap_or(token);
            let byte = u8::from_str_radix(hex, 16).map_err(|_| {
                format!(
                    "{}:{}: byte inválido `{token}`",
                    caminho.display(),
                    indice + 1
                )
            })?;
            palavras.push(byte);
        }
    }
    if palavras.is_empty() {
        return Err(format!("{}: nenhum byte na entrada", caminho.display()));
    }
    Ok(palavras)
}
