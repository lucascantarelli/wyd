//! Regras puras da guarda `P5`: IO proibido em `src/` e teto de 300 linhas.
//!
//! A leitura dos fontes usa `std::fs` de fora das camadas do crate. A guarda de IO
//! vale para `src/` exceto o comando gerador em `src/bin/gerar/`, que é a fronteira
//! de arquivo do `wyd-protocol-gerar`; o teto vale para `src/`, com `src/gerado/`
//! dispensado por conter tabelas geradas.

use std::fs;
use std::path::{Path, PathBuf};

pub(super) const TETO_DE_LINHAS: usize = 300;
const CAMINHO_DO_COMANDO_GERADOR: &str = "src/bin/gerar/";

const TERMOS_PROIBIDOS: [&str; 26] = [
    "std::fs",
    "std::io",
    "std::net",
    "std::process",
    "std::env",
    "std::time",
    "std::thread",
    "reqwest",
    "sqlx",
    "tokio",
    "axum",
    "hyper",
    "diesel",
    "postgres",
    "rusqlite",
    "sea_orm",
    "TcpStream",
    "TcpListener",
    "UdpSocket",
    "SocketAddr",
    "File::",
    "OpenOptions",
    "Command::new",
    "println!",
    "eprintln!",
    "print!",
];

pub(super) struct ArquivoFonte {
    pub(super) caminho: String,
    pub(super) conteudo: String,
}

fn arquivos_rs(dir: &Path, saida: &mut Vec<PathBuf>) -> Result<(), String> {
    let entradas = fs::read_dir(dir).map_err(|erro| format!("lê {}: {erro}", dir.display()))?;
    for entrada in entradas {
        let entrada = entrada.map_err(|erro| format!("lê {}: {erro}", dir.display()))?;
        let caminho = entrada.path();
        if caminho.is_dir() {
            arquivos_rs(&caminho, saida)?;
        } else if caminho.extension().is_some_and(|ext| ext == "rs") {
            saida.push(caminho);
        }
    }
    Ok(())
}

pub(super) fn carregar_src(raiz: &Path) -> Result<Vec<ArquivoFonte>, String> {
    let src = raiz.join("src");
    let mut caminhos = Vec::new();
    arquivos_rs(&src, &mut caminhos)?;
    caminhos.sort();
    if caminhos.is_empty() {
        return Err(format!("nenhum .rs em {}", src.display()));
    }
    let mut fontes = Vec::new();
    for caminho in caminhos {
        let relativo = caminho
            .strip_prefix(raiz)
            .unwrap_or(&caminho)
            .to_string_lossy()
            .replace('\\', "/");
        let conteudo =
            fs::read_to_string(&caminho).map_err(|erro| format!("lê {relativo}: {erro}"))?;
        fontes.push(ArquivoFonte {
            caminho: relativo,
            conteudo,
        });
    }
    Ok(fontes)
}

fn codigo_da_linha(linha: &str, em_bloco: &mut bool) -> String {
    let mut saida = String::with_capacity(linha.len());
    let mut caracteres = linha.chars().peekable();
    while let Some(caractere) = caracteres.next() {
        if *em_bloco {
            if caractere == '*' && caracteres.peek() == Some(&'/') {
                caracteres.next();
                *em_bloco = false;
            }
            continue;
        }
        match caractere {
            '/' if caracteres.peek() == Some(&'/') => break,
            '/' if caracteres.peek() == Some(&'*') => {
                caracteres.next();
                *em_bloco = true;
            }
            '"' => {
                saida.push(' ');
                while let Some(c) = caracteres.next() {
                    if c == '\\' {
                        caracteres.next();
                    } else if c == '"' {
                        break;
                    }
                }
            }
            '\'' => {
                let mut copia = caracteres.clone();
                let primeiro = copia.next();
                let segundo = copia.next();
                let eh_literal =
                    matches!((primeiro, segundo), (Some('\\'), _) | (Some(_), Some('\'')));
                if eh_literal {
                    saida.push(' ');
                    while let Some(c) = caracteres.next() {
                        if c == '\\' {
                            caracteres.next();
                        } else if c == '\'' {
                            break;
                        }
                    }
                } else {
                    saida.push(caractere);
                }
            }
            _ => saida.push(caractere),
        }
    }
    saida
}

fn inicio_de_cfg_test(linha: &str) -> Option<&str> {
    let resto = linha.strip_prefix("#[")?;
    let fim = resto.find(']')?;
    let atributo: String = resto[..fim]
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    (atributo == "cfg(test)").then_some(&resto[fim + 1..])
}

struct BlocoCfgTest {
    ativo: bool,
    chaves: i32,
    parenteses: i32,
    colchetes: i32,
    abriu_item: bool,
}

impl BlocoCfgTest {
    fn novo() -> Self {
        Self {
            ativo: false,
            chaves: 0,
            parenteses: 0,
            colchetes: 0,
            abriu_item: false,
        }
    }

    fn iniciar(&mut self, resto: &str) {
        self.ativo = true;
        self.chaves = 0;
        self.parenteses = 0;
        self.colchetes = 0;
        self.abriu_item = false;
        self.consumir(resto);
    }

    fn consumir(&mut self, codigo: &str) {
        for caractere in codigo.chars() {
            match caractere {
                '{' => {
                    self.chaves += 1;
                    self.abriu_item = true;
                }
                '}' => {
                    self.chaves -= 1;
                    if self.chaves <= 0 && self.abriu_item {
                        self.encerrar();
                        return;
                    }
                }
                '(' => self.parenteses += 1,
                ')' => self.parenteses -= 1,
                '[' => self.colchetes += 1,
                ']' => self.colchetes -= 1,
                ';' if self.chaves == 0
                    && self.parenteses == 0
                    && self.colchetes == 0
                    && !self.abriu_item =>
                {
                    self.encerrar();
                    return;
                }
                _ => {}
            }
        }
    }

    fn encerrar(&mut self) {
        self.ativo = false;
        self.chaves = 0;
        self.parenteses = 0;
        self.colchetes = 0;
        self.abriu_item = false;
    }
}

fn comeca_com_palavra(linha: &str, palavra: &str) -> bool {
    linha
        .strip_prefix(palavra)
        .is_some_and(|resto| resto.chars().next().is_some_and(char::is_whitespace))
}

fn apos_visibilidade(linha: &str) -> &str {
    let linha = linha.trim();
    let Some(resto) = linha.strip_prefix("pub") else {
        return linha;
    };
    let Some(primeiro) = resto.chars().next() else {
        return linha;
    };
    if !primeiro.is_whitespace() && primeiro != '(' {
        return linha;
    }
    let resto = resto.trim_start();
    if let Some(sem_abre) = resto.strip_prefix('(') {
        match sem_abre.find(')') {
            Some(fim) => sem_abre[fim + 1..].trim_start(),
            None => linha,
        }
    } else {
        resto
    }
}

fn inicio_de_use(linha: &str) -> bool {
    comeca_com_palavra(apos_visibilidade(linha), "use")
}

fn linhas_de_producao(texto: &str) -> Vec<(usize, String)> {
    let todas: Vec<&str> = texto.lines().collect();
    let mut linhas = Vec::new();
    let mut pulo = BlocoCfgTest::novo();
    let mut em_bloco = false;
    let mut i = 0;
    while i < todas.len() {
        let numero = i + 1;
        let codigo = codigo_da_linha(todas[i], &mut em_bloco);
        let trim = codigo.trim();
        if pulo.ativo {
            pulo.consumir(trim);
            i += 1;
            continue;
        }
        if let Some(resto) = inicio_de_cfg_test(trim) {
            pulo.iniciar(resto.trim());
            i += 1;
            continue;
        }
        if inicio_de_use(trim) {
            let mut declaracao = trim.to_string();
            while !declaracao.contains(';') && i + 1 < todas.len() {
                i += 1;
                let proxima = codigo_da_linha(todas[i], &mut em_bloco);
                declaracao.push(' ');
                declaracao.push_str(proxima.trim());
            }
            linhas.push((numero, declaracao));
        } else {
            linhas.push((numero, codigo));
        }
        i += 1;
    }
    linhas
}

fn termo_proibido_em_uso(linha: &str, termo: &str) -> bool {
    if linha.contains(termo) {
        return true;
    }
    let Some((raiz, modulo)) = termo.split_once("::") else {
        return false;
    };
    let tokens: Vec<&str> = linha
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|t| !t.is_empty())
        .collect();
    tokens.contains(&raiz) && tokens.contains(&modulo)
}

pub(super) fn violacoes_de_io(fontes: &[ArquivoFonte]) -> Vec<String> {
    let mut violacoes = Vec::new();
    for fonte in fontes {
        if fonte.caminho.starts_with(CAMINHO_DO_COMANDO_GERADOR) {
            continue;
        }
        for (numero, linha) in linhas_de_producao(&fonte.conteudo) {
            let codigo = linha.trim();
            for termo in TERMOS_PROIBIDOS {
                let proibido = if inicio_de_use(codigo) {
                    termo_proibido_em_uso(codigo, termo)
                } else {
                    codigo.contains(termo)
                };
                if proibido {
                    violacoes.push(format!(
                        "{}:{numero} usa termo proibido `{termo}`",
                        fonte.caminho
                    ));
                }
            }
        }
    }
    violacoes.sort();
    violacoes.dedup();
    violacoes
}

pub(super) fn violacoes_de_dependencias(manifesto: &str) -> Vec<String> {
    let mut secao = String::new();
    let mut violacoes = Vec::new();
    for (indice, linha) in manifesto.lines().enumerate() {
        let codigo = linha.split('#').next().unwrap_or(linha).trim();
        if codigo.is_empty() {
            continue;
        }
        if codigo.starts_with('[') && codigo.ends_with(']') {
            secao = codigo.trim_matches(&['[', ']'][..]).to_string();
            continue;
        }
        let producao = secao == "dependencies"
            || secao.starts_with("dependencies.")
            || secao == "build-dependencies"
            || secao.ends_with(".dependencies")
            || secao.ends_with(".build-dependencies");
        if producao && codigo.contains('=') {
            let nome = codigo.split('=').next().unwrap_or("").trim();
            violacoes.push(format!(
                "Cargo.toml:{} declara dependência de produção `{nome}`",
                indice + 1
            ));
        }
    }
    violacoes
}

pub(super) fn violacoes_de_teto(fontes: &[ArquivoFonte], limite: usize) -> Vec<String> {
    let mut acima: Vec<String> = fontes
        .iter()
        .filter(|fonte| !fonte.caminho.starts_with("src/gerado/"))
        .filter_map(|fonte| {
            let linhas = fonte.conteudo.lines().count();
            (linhas > limite).then(|| format!("{} ({linhas} linhas)", fonte.caminho))
        })
        .collect();
    acima.sort();
    acima.dedup();
    acima
}

pub(super) fn raiz_do_crate() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub(super) fn fonte(caminho: &str, conteudo: String) -> ArquivoFonte {
    ArquivoFonte {
        caminho: caminho.to_string(),
        conteudo,
    }
}
