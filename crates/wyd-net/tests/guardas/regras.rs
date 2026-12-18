//! Regras da guarda da `N5`: fronteira de importação entre camadas e teto de 300 linhas em `src/`.
//!
//! A leitura dos fontes usa `std::fs` de fora das camadas do crate. O teto vale para os
//! módulos de `src/` (`Q11`/`Q18`); `tests/` não entra na contagem. A guarda lê `use` agrupado
//! e de várias linhas, ignora comentário e o item marcado com `#[cfg(test)]` sem esconder o
//! código de produção que vem depois.

use std::fs;
use std::path::{Path, PathBuf};

pub const TETO_DE_LINHAS: usize = 300;

pub struct ArquivoFonte {
    pub caminho: String,
    pub conteudo: String,
}

const MODULOS_RAIZ: &[&str] = &[
    "adaptador",
    "aplicacao",
    "backpressure",
    "dominio",
    "error",
    "modelo",
    "observability",
    "porta",
    "probe",
    "protocol_bridge",
    "rate_limit",
    "session",
    "transport",
    "validacao",
    "validation",
];
const MODELO: &[&str] = &["modelo", "error"];
const DOMINIO: &[&str] = &["dominio", "modelo", "error"];
const PORTA: &[&str] = &["porta", "modelo", "error"];
const APLICACAO: &[&str] = &["aplicacao", "dominio", "modelo", "porta", "error"];
const ADAPTADOR_TOKIO: &[&str] = &["adaptador", "aplicacao", "modelo", "porta", "error"];
const ADAPTADOR: &[&str] = &["adaptador"];
const OBSERVABILITY: &[&str] = &["observability", "porta", "error"];
const PROTOCOL_BRIDGE: &[&str] = &["protocol_bridge", "error"];
const VALIDACAO: &[&str] = &["validacao", "modelo", "error"];
const FACADE_BACKPRESSURE: &[&str] = &["backpressure", "dominio"];
const FACADE_RATE_LIMIT: &[&str] = &["rate_limit", "dominio"];
const FACADE_VALIDATION: &[&str] = &["validation", "validacao", "modelo"];
const FACADE_TRANSPORT: &[&str] = &["transport", "adaptador", "modelo"];
const FACADE_PROBE: &[&str] = &["probe", "adaptador"];
const FACADE_SESSION: &[&str] = &["session", "dominio", "modelo", "error"];
const ERROR: &[&str] = &["error"];
const TERMOS_STD_PROIBIDOS: &[&str] = &["std::fs", "std::process", "std::env"];
const TERMOS_REDE_RELOGIO: &[&str] = &[
    "TcpStream",
    "TcpListener",
    "UdpSocket",
    "Instant",
    "SystemTime",
];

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

pub fn carregar_src(raiz: &Path) -> Result<Vec<ArquivoFonte>, String> {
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

pub fn raiz_do_crate() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub fn fonte(caminho: &str, conteudo: &str) -> ArquivoFonte {
    ArquivoFonte {
        caminho: caminho.to_string(),
        conteudo: conteudo.to_string(),
    }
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

fn inicio_de_cfg_test(linha: &str) -> Option<&str> {
    let resto = linha.strip_prefix("#[")?;
    let fim = resto.find(']')?;
    let atributo: String = resto[..fim]
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    (atributo == "cfg(test)").then_some(&resto[fim + 1..])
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

fn declara_extern_crate_tokio(linha: &str) -> bool {
    let linha = apos_visibilidade(linha);
    let Some(resto) = linha.strip_prefix("extern") else {
        return false;
    };
    if !resto.chars().next().is_some_and(char::is_whitespace) {
        return false;
    }
    let Some(resto) = resto.trim_start().strip_prefix("crate") else {
        return false;
    };
    if !resto.chars().next().is_some_and(char::is_whitespace) {
        return false;
    }
    let nome: String = resto
        .trim_start()
        .chars()
        .take_while(|c| eh_identificador(*c))
        .collect();
    nome == "tokio"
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

fn eh_adaptador_tokio(relativo: &str) -> bool {
    relativo == "adaptador/tokio.rs" || relativo.starts_with("adaptador/tokio/")
}

fn camada(caminho: &str) -> Option<(&'static [&'static str], bool)> {
    let relativo = caminho.strip_prefix("src/").unwrap_or(caminho);
    if relativo == "lib.rs" {
        return Some((MODULOS_RAIZ, false));
    }
    let primeiro = relativo.split('/').next().unwrap_or(relativo);
    let primeiro = if primeiro == relativo {
        primeiro.strip_suffix(".rs").unwrap_or(primeiro)
    } else {
        primeiro
    };
    let permitidas = match primeiro {
        "modelo" => MODELO,
        "dominio" => DOMINIO,
        "porta" => PORTA,
        "aplicacao" => APLICACAO,
        "adaptador" if eh_adaptador_tokio(relativo) => ADAPTADOR_TOKIO,
        "adaptador" => ADAPTADOR,
        "observability" => OBSERVABILITY,
        "protocol_bridge" => PROTOCOL_BRIDGE,
        "validacao" => VALIDACAO,
        "backpressure" => FACADE_BACKPRESSURE,
        "rate_limit" => FACADE_RATE_LIMIT,
        "validation" => FACADE_VALIDATION,
        "transport" => FACADE_TRANSPORT,
        "probe" => FACADE_PROBE,
        "session" => FACADE_SESSION,
        "error" => ERROR,
        _ => return None,
    };
    Some((
        permitidas,
        primeiro == "adaptador" && eh_adaptador_tokio(relativo),
    ))
}

fn caminhos_do_use(linha: &str) -> Vec<String> {
    let linha = apos_visibilidade(linha);
    let Some(resto) = linha.strip_prefix("use") else {
        return Vec::new();
    };
    let resto = resto.trim().trim_end_matches(';').trim();
    let resto = resto.strip_prefix("::").unwrap_or(resto);
    let mut caminhos = Vec::new();
    expandir_use(resto, "", &mut caminhos);
    caminhos
}

fn expandir_use(arvore: &str, prefixo: &str, saida: &mut Vec<String>) {
    let arvore = arvore.trim();
    if arvore.is_empty() {
        return;
    }
    let mut partes = Vec::new();
    let mut inicio = 0;
    let mut profundidade = 0i32;
    for (indice, caractere) in arvore.char_indices() {
        match caractere {
            '{' => profundidade += 1,
            '}' => profundidade -= 1,
            ',' if profundidade == 0 => {
                partes.push(&arvore[inicio..indice]);
                inicio = indice + 1;
            }
            _ => {}
        }
    }
    partes.push(&arvore[inicio..]);
    for parte in partes {
        let parte = parte.trim();
        if parte.is_empty() {
            continue;
        }
        let parte = parte.split(" as ").next().unwrap_or(parte).trim();
        if let Some(posicao) = parte.find('{') {
            let antes = parte[..posicao].trim().trim_end_matches("::");
            let depois = parte[posicao + 1..].trim_end_matches('}').trim();
            let novo_prefixo = if antes.is_empty() {
                prefixo.to_string()
            } else if prefixo.is_empty() {
                antes.to_string()
            } else {
                format!("{prefixo}::{antes}")
            };
            expandir_use(depois, &novo_prefixo, saida);
        } else {
            let parte = parte.trim_end_matches('}').trim();
            if parte == "self" {
                if !prefixo.is_empty() {
                    saida.push(prefixo.to_string());
                }
            } else {
                let caminho = if prefixo.is_empty() {
                    parte.to_string()
                } else {
                    format!("{prefixo}::{parte}")
                };
                saida.push(caminho);
            }
        }
    }
}

fn eh_identificador(caractere: char) -> bool {
    caractere.is_ascii_alphanumeric() || caractere == '_'
}

fn contem_palavra(codigo: &str, palavra: &str) -> bool {
    let mut inicio = 0;
    while let Some(posicao) = codigo[inicio..].find(palavra) {
        let indice = inicio + posicao;
        let fim = indice + palavra.len();
        let antes = codigo[..indice].chars().next_back();
        let depois = codigo[fim..].chars().next();
        if !antes.is_some_and(|c| eh_identificador(c) || c == '.')
            && !depois.is_some_and(eh_identificador)
        {
            return true;
        }
        inicio = fim;
    }
    false
}

fn contem_crate_tokio(codigo: &str) -> bool {
    let mut inicio = 0;
    while let Some(posicao) = codigo[inicio..].find("tokio::") {
        let indice = inicio + posicao;
        let antes = codigo[..indice].chars().next_back();
        if !antes.is_some_and(|c| eh_identificador(c) || c == ':' || c == '.') {
            return true;
        }
        inicio = indice + "tokio::".len();
    }
    false
}

fn modulo_local_declarado(linhas: &[(usize, String)], modulo: &str) -> bool {
    let alvo = format!("mod {modulo};");
    linhas.iter().any(|(_, linha)| {
        let codigo = linha.trim();
        let codigo = if let Some(resto) = codigo.strip_prefix("pub ") {
            resto
        } else if codigo.starts_with("pub(") {
            match codigo.find(" mod ") {
                Some(posicao) => &codigo[posicao + 1..],
                None => return false,
            }
        } else {
            codigo
        };
        codigo == alvo
    })
}

fn violacao_de_termo(caminho: &str, numero: usize, termo: &str) -> String {
    format!("{caminho}:{numero} usa termo de IO/relógio proibido `{termo}`")
}

fn violacoes_do_caminho_std(
    caminho: &str,
    numero: usize,
    importado: &str,
    adaptador_tokio: bool,
) -> Vec<String> {
    let mut violacoes = Vec::new();
    for &termo in TERMOS_STD_PROIBIDOS {
        if importado.contains(termo) {
            violacoes.push(violacao_de_termo(caminho, numero, termo));
        }
    }
    if !adaptador_tokio {
        for segmento in importado.split("::") {
            if TERMOS_REDE_RELOGIO.contains(&segmento) {
                violacoes.push(violacao_de_termo(caminho, numero, segmento));
            }
        }
    }
    violacoes
}

pub fn violacoes_de_tokio(fontes: &[ArquivoFonte]) -> Vec<String> {
    let mut violacoes = Vec::new();
    for fonte in fontes {
        if fonte
            .caminho
            .strip_prefix("src/")
            .is_some_and(eh_adaptador_tokio)
        {
            continue;
        }
        for (numero, linha) in linhas_de_producao(&fonte.conteudo) {
            let trim = linha.trim();
            let usa_tokio = if inicio_de_use(trim) {
                caminhos_do_use(trim)
                    .iter()
                    .any(|caminho| caminho.split("::").next() == Some("tokio"))
                    || contem_crate_tokio(trim)
            } else {
                contem_crate_tokio(trim) || declara_extern_crate_tokio(trim)
            };
            if usa_tokio {
                violacoes.push(format!(
                    "{}:{numero} usa `tokio` fora de `adaptador/tokio`",
                    fonte.caminho
                ));
            }
        }
    }
    violacoes.sort();
    violacoes.dedup();
    violacoes
}

pub fn violacoes_de_importacao(fontes: &[ArquivoFonte]) -> Vec<String> {
    let mut violacoes = violacoes_de_tokio(fontes);
    for fonte in fontes {
        let Some((permitidas, adaptador_tokio)) = camada(&fonte.caminho) else {
            let primeiro = fonte
                .caminho
                .strip_prefix("src/")
                .unwrap_or(&fonte.caminho)
                .split('/')
                .next()
                .unwrap_or(&fonte.caminho);
            violacoes.push(format!(
                "{}: módulo sem regra de importação (`{primeiro}`)",
                fonte.caminho
            ));
            continue;
        };
        let linhas = linhas_de_producao(&fonte.conteudo);
        for (numero, linha) in &linhas {
            let numero = *numero;
            let trim = linha.trim();
            if inicio_de_use(trim) {
                for importado in caminhos_do_use(trim) {
                    let mut partes = importado.split("::").filter(|p| !p.is_empty());
                    let Some(raiz) = partes.next() else {
                        continue;
                    };
                    match raiz {
                        "crate" => {
                            let Some(alvo) = partes.next() else {
                                violacoes.push(format!(
                                    "{}:{numero} importa `{importado}` sem módulo interno",
                                    fonte.caminho
                                ));
                                continue;
                            };
                            if !permitidas.contains(&alvo) {
                                violacoes.push(format!(
                                    "{}:{numero} importa `{importado}` (camada não permite `{alvo}`; permitido: {})",
                                    fonte.caminho,
                                    permitidas.join(", ")
                                ));
                            }
                        }
                        "self" | "super" | "tokio" => {}
                        "std" | "core" | "alloc" => {
                            violacoes.extend(violacoes_do_caminho_std(
                                &fonte.caminho,
                                numero,
                                &importado,
                                adaptador_tokio,
                            ));
                        }
                        outro if modulo_local_declarado(&linhas, outro) => {}
                        outro => {
                            violacoes.push(format!(
                                "{}:{numero} usa crate externo `{outro}` fora da fronteira",
                                fonte.caminho
                            ));
                        }
                    }
                }
                continue;
            }
            let linha_codigo = trim;
            if linha_codigo.is_empty() {
                continue;
            }
            for &termo in TERMOS_STD_PROIBIDOS {
                if linha_codigo.contains(termo) {
                    violacoes.push(violacao_de_termo(&fonte.caminho, numero, termo));
                }
            }
            if !adaptador_tokio {
                for &termo in TERMOS_REDE_RELOGIO {
                    if contem_palavra(linha_codigo, termo) {
                        violacoes.push(violacao_de_termo(&fonte.caminho, numero, termo));
                    }
                }
            }
        }
    }
    violacoes.sort();
    violacoes.dedup();
    violacoes
}

pub fn violacoes_de_teto(fontes: &[ArquivoFonte], limite: usize) -> Vec<String> {
    let mut acima: Vec<String> = fontes
        .iter()
        .filter_map(|fonte| {
            let linhas = fonte.conteudo.lines().count();
            (linhas > limite).then(|| format!("{} ({linhas} linhas)", fonte.caminho))
        })
        .collect();
    acima.sort();
    acima.dedup();
    acima
}
