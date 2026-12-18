//! Guardas da `B6`: importação entre camadas, dependências e teto de 300 linhas.
//!
//! O código de produção de cada camada só pode citar caminhos `crate::...` da própria
//! camada ou das camadas internas permitidas: `modelo` só importa `modelo`; `dominio`
//! importa `dominio`/`modelo`; `reporting` importa `reporting`/`modelo`/`dominio`;
//! `porta` importa `porta`/`modelo`; `aplicacao` importa `aplicacao`/`dominio`/`modelo`/
//! `porta`/`reporting`; `adaptador` importa `adaptador`/`modelo`/`porta`/`reporting`;
//! `bootstrap` é a raiz de composição, `lib.rs` só declara/reexporta módulos internos
//! e `main.rs` usa `wyd_bots::bootstrap`. `wyd_sim`/`wyd_protocol` ficam restritos a
//! `adaptador/`. Comentários e blocos `#[cfg(test)]` ficam fora da leitura de produção.

use std::fs;
use std::path::{Path, PathBuf};

const TETO_DE_LINHAS: usize = 300;

const TERMOS_DE_SOCKET: [&str; 3] = ["TcpListener", "TcpStream", "UdpSocket"];
const TERMOS_DE_CLIENTE: [&str; 3] = ["reqwest", "sqlx", "tokio"];

const TODAS_AS_CAMADAS: &[&str] = &[
    "adaptador",
    "aplicacao",
    "bootstrap",
    "dominio",
    "modelo",
    "porta",
    "reporting",
];

fn termos_de_rede() -> Vec<&'static str> {
    let mut termos = TERMOS_DE_SOCKET.to_vec();
    termos.extend(TERMOS_DE_CLIENTE);
    termos
}

fn termos_puros() -> Vec<&'static str> {
    let mut termos = vec!["std::"];
    termos.extend(termos_de_rede());
    termos
}

fn termos_sem_processo() -> Vec<&'static str> {
    let mut termos = vec!["std::env", "std::fs", "std::io", "std::process"];
    termos.extend(termos_de_rede());
    termos
}

fn termos_sem_rede_ou_ambiente() -> Vec<&'static str> {
    let mut termos = vec!["std::env", "std::fs", "std::io", "std::net", "std::process"];
    termos.extend(termos_de_rede());
    termos
}

fn termos_do_adaptador() -> Vec<&'static str> {
    let mut termos = vec!["std::env", "std::fs", "std::process"];
    termos.extend(TERMOS_DE_CLIENTE);
    termos
}

fn termos_do_bootstrap() -> Vec<&'static str> {
    let mut termos = vec!["std::fs", "std::io", "std::net"];
    termos.extend(termos_de_rede());
    termos
}

fn termos_do_main() -> Vec<&'static str> {
    let mut termos = vec!["std::env", "std::fs", "std::io", "std::net"];
    termos.extend(termos_de_rede());
    termos
}

struct Camada {
    permitidas: &'static [&'static str],
    proibidos: Vec<&'static str>,
}

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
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

struct ArquivoFonte {
    relativo: String,
    conteudo: String,
}

fn carregar_src(raiz: &Path) -> Result<Vec<ArquivoFonte>, String> {
    let mut caminhos = Vec::new();
    arquivos_rs(raiz, &mut caminhos)?;
    caminhos.sort();
    if caminhos.is_empty() {
        return Err(format!("nenhum .rs em {}", raiz.display()));
    }
    caminhos
        .into_iter()
        .map(|caminho| {
            let relativo = caminho
                .strip_prefix(raiz)
                .unwrap_or(&caminho)
                .to_string_lossy()
                .replace('\\', "/");
            let conteudo =
                fs::read_to_string(&caminho).map_err(|erro| format!("lê {relativo}: {erro}"))?;
            Ok(ArquivoFonte { relativo, conteudo })
        })
        .collect()
}

fn sem_comentario(linha: &str) -> &str {
    linha.split("//").next().unwrap_or(linha)
}

fn producao(texto: &str) -> &str {
    let mut inicio = 0;
    for linha in texto.split_inclusive('\n') {
        if sem_comentario(linha)
            .trim_start()
            .starts_with("#[cfg(test)]")
        {
            return &texto[..inicio];
        }
        inicio += linha.len();
    }
    texto
}

fn raizes(codigo: &str, prefixo: &str) -> Vec<String> {
    let mut encontradas = Vec::new();
    for linha in codigo.lines() {
        let mut resto = sem_comentario(linha);
        while let Some(posicao) = resto.find(prefixo) {
            let depois = &resto[posicao + prefixo.len()..];
            let raiz: String = depois
                .chars()
                .take_while(|caractere| caractere.is_ascii_alphanumeric() || *caractere == '_')
                .collect();
            if !raiz.is_empty() {
                encontradas.push(raiz);
            }
            resto = depois;
        }
    }
    encontradas
}

fn regra_de(relativo: &str) -> Result<Camada, String> {
    let primeiro = relativo.split('/').next().unwrap_or(relativo);
    let camada = match primeiro {
        "lib.rs" => Camada {
            permitidas: TODAS_AS_CAMADAS,
            proibidos: termos_sem_rede_ou_ambiente(),
        },
        "modelo" => Camada {
            permitidas: &["modelo"],
            proibidos: termos_puros(),
        },
        "dominio" => Camada {
            permitidas: &["dominio", "modelo"],
            proibidos: termos_puros(),
        },
        "reporting" => Camada {
            permitidas: &["dominio", "modelo", "reporting"],
            proibidos: termos_puros(),
        },
        "porta" => Camada {
            permitidas: &["modelo", "porta"],
            proibidos: termos_sem_processo(),
        },
        "aplicacao" => Camada {
            permitidas: &["aplicacao", "dominio", "modelo", "porta", "reporting"],
            proibidos: termos_sem_rede_ou_ambiente(),
        },
        "adaptador" => Camada {
            permitidas: &["adaptador", "modelo", "porta", "reporting"],
            proibidos: termos_do_adaptador(),
        },
        "bootstrap" => Camada {
            permitidas: TODAS_AS_CAMADAS,
            proibidos: termos_do_bootstrap(),
        },
        "main.rs" => Camada {
            permitidas: &[],
            proibidos: termos_do_main(),
        },
        outro => return Err(format!("camada sem regra de importação: {outro}")),
    };
    Ok(camada)
}

fn publicas_permitidas(relativo: &str) -> &'static [&'static str] {
    match relativo {
        "main.rs" => &["bootstrap"],
        _ => &[],
    }
}

fn listar(permitidas: &[&str]) -> String {
    if permitidas.is_empty() {
        "nenhuma".to_string()
    } else {
        permitidas.join(", ")
    }
}

fn violacoes_de_importacao(raiz: &Path) -> Result<Vec<String>, String> {
    let mut violacoes = Vec::new();
    for fonte in carregar_src(raiz)? {
        let relativo = &fonte.relativo;
        let camada = regra_de(relativo)?;
        let codigo = producao(&fonte.conteudo);
        for importada in raizes(codigo, "crate::") {
            if !camada.permitidas.contains(&importada.as_str()) {
                violacoes.push(format!(
                    "{relativo}: importa crate::{importada} (permitido: {})",
                    listar(camada.permitidas)
                ));
            }
        }
        for dependencia in ["wyd_sim", "wyd_protocol"] {
            let prefixo = format!("{dependencia}::");
            if relativo.starts_with("adaptador/") {
                continue;
            }
            if !raizes(codigo, &prefixo).is_empty() {
                violacoes.push(format!(
                    "{relativo}: importa {dependencia} fora de adaptador/"
                ));
            }
        }
        let publicas = publicas_permitidas(relativo);
        for importada in raizes(codigo, "wyd_bots::") {
            if !publicas.contains(&importada.as_str()) {
                violacoes.push(format!(
                    "{relativo}: importa wyd_bots::{importada} (permitido: {})",
                    listar(publicas)
                ));
            }
        }
        for (indice, linha) in codigo.lines().enumerate() {
            let codigo = sem_comentario(linha);
            for termo in &camada.proibidos {
                if codigo.contains(termo) {
                    violacoes.push(format!(
                        "{relativo}:{} usa termo proibido `{termo}`",
                        indice + 1
                    ));
                }
            }
        }
    }
    violacoes.sort();
    violacoes.dedup();
    Ok(violacoes)
}

fn modulos_acima_do_teto(raiz: &Path, teto: usize) -> Result<(), String> {
    let mut acima = Vec::new();
    for fonte in carregar_src(raiz)? {
        let linhas = fonte.conteudo.lines().count();
        if linhas > teto {
            acima.push(format!("{} ({linhas} linhas)", fonte.relativo));
        }
    }
    if acima.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "módulos acima de {teto} linhas: {}",
            acima.join(", ")
        ))
    }
}

struct PastaTemporaria(PathBuf);

impl PastaTemporaria {
    fn nova(nome: &str) -> Self {
        let caminho = std::env::temp_dir().join(format!("wyd-bots-{}-{nome}", std::process::id()));
        let _ = fs::remove_dir_all(&caminho);
        fs::create_dir_all(&caminho).expect("cria pasta temporária");
        Self(caminho)
    }

    fn escrever(&self, relativo: &str, conteudo: &str) {
        let caminho = self.0.join(relativo);
        if let Some(pai) = caminho.parent() {
            fs::create_dir_all(pai).expect("cria diretório do módulo");
        }
        fs::write(caminho, conteudo).expect("escreve módulo");
    }
}

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tem_violacao(violacoes: &[String], prefixo: &str, trecho: &str) -> bool {
    violacoes
        .iter()
        .any(|violacao| violacao.contains(prefixo) && violacao.contains(trecho))
}

#[test]
fn camadas_so_importam_para_dentro() {
    let raiz = src();
    let arquivos = carregar_src(&raiz).expect("lê src");
    assert!(
        arquivos.iter().any(|fonte| fonte.relativo.contains('/')),
        "a varredura precisa descer em subpastas"
    );
    let violacoes = violacoes_de_importacao(&raiz).expect("lê src");
    assert!(
        violacoes.is_empty(),
        "importações fora da camada:\n{}",
        violacoes.join("\n")
    );
}

#[test]
fn guarda_de_importacao_reprova_modulo_camada_e_dependencia() {
    let pasta = PastaTemporaria::nova("importacao");
    pasta.escrever(
        "modelo/invadido.rs",
        "use crate::dominio::veredito::qa_passou;\nuse std::net::TcpStream;\n",
    );
    pasta.escrever(
        "dominio/invadido.rs",
        "use wyd_protocol::PROTOCOL_VERSION;\nuse wyd_sim::hash::fnv1a;\n",
    );
    pasta.escrever(
        "aplicacao/invadida.rs",
        "use crate::adaptador::cliente::http::ClienteHttp;\nuse std::env::var;\nuse sqlx::PgPool;\n",
    );
    pasta.escrever("bootstrap/invadido.rs", "use std::net::TcpStream;\n");
    pasta.escrever(
        "reporting/invadido.rs",
        "use crate::porta::relogio::PortaDeRelogio;\n",
    );
    pasta.escrever(
        "porta/invadido.rs",
        "use crate::adaptador::cliente::http::ClienteHttp;\n",
    );
    pasta.escrever(
        "adaptador/invadido.rs",
        "use crate::aplicacao::executar_cenario::executar;\n",
    );
    pasta.escrever(
        "modelo/comentario.rs",
        "// #[cfg(test)]\nuse crate::dominio::veredito::qa_passou;\n",
    );
    pasta.escrever(
        "modelo/ok.rs",
        "use crate::modelo::passo::Passo;\n// use crate::adaptador::Francamente;\n#[cfg(test)]\nmod tests {\n    use std::net::TcpStream;\n}\n",
    );
    pasta.escrever("dominio/ok.rs", "use crate::modelo::cenario::Cenario;\n");
    pasta.escrever(
        "reporting/ok.rs",
        "use crate::dominio::veredito::qa_passou;\n",
    );
    pasta.escrever(
        "porta/ok.rs",
        "use std::time::Duration;\nuse crate::modelo::cenario::CenarioMovimento;\n",
    );
    pasta.escrever(
        "aplicacao/ok.rs",
        "use crate::porta::relogio::PortaDeRelogio;\n",
    );
    pasta.escrever(
        "adaptador/ok.rs",
        "use wyd_protocol::PROTOCOL_VERSION;\nuse wyd_sim::hash::fnv1a;\nuse crate::reporting::RelatorioCarga;\n",
    );
    pasta.escrever(
        "bootstrap/ok.rs",
        "use std::env::var;\nuse crate::adaptador::cliente::http::ClienteHttp;\n",
    );
    pasta.escrever(
        "main.rs",
        "fn main() { wyd_bots::bootstrap::processo::executar(); }\nuse wyd_bots::modelo::Cenario;\nuse std::net::TcpStream;\n",
    );
    pasta.escrever("lib.rs", "pub mod modelo;\nuse std::net::TcpStream;\n");

    let violacoes = violacoes_de_importacao(&pasta.0).expect("analisa árvore");
    assert!(
        tem_violacao(&violacoes, "modelo/invadido.rs", "crate::dominio"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "modelo/invadido.rs:2", "std::"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "dominio/invadido.rs", "wyd_protocol"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "aplicacao/invadida.rs", "crate::adaptador"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "aplicacao/invadida.rs:2", "std::env"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "bootstrap/invadido.rs", "std::net"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "dominio/invadido.rs", "wyd_sim"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "aplicacao/invadida.rs:3", "sqlx"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "reporting/invadido.rs", "crate::porta"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "porta/invadido.rs", "crate::adaptador"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "adaptador/invadido.rs", "crate::aplicacao"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "modelo/comentario.rs", "crate::dominio"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "main.rs", "wyd_bots::modelo"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "main.rs:3", "std::net"),
        "{violacoes:?}"
    );
    assert!(
        tem_violacao(&violacoes, "lib.rs", "std::net"),
        "{violacoes:?}"
    );
    for valido in [
        "modelo/ok.rs",
        "dominio/ok.rs",
        "reporting/ok.rs",
        "porta/ok.rs",
        "aplicacao/ok.rs",
        "adaptador/ok.rs",
        "bootstrap/ok.rs",
    ] {
        assert!(
            !violacoes.iter().any(|violacao| violacao.contains(valido)),
            "módulo válido reprovado ({valido}): {violacoes:?}"
        );
    }
}

#[test]
fn nenhum_modulo_passou_de_300_linhas() {
    modulos_acima_do_teto(&src(), TETO_DE_LINHAS).unwrap_or_else(|erro| panic!("{erro}"));
}

#[test]
fn guarda_de_teto_reprova_pelo_nome_do_modulo() {
    let pasta = PastaTemporaria::nova("teto");
    pasta.escrever("dominio/ok.rs", &"// linha\n".repeat(TETO_DE_LINHAS));
    pasta.escrever(
        "dominio/grande.rs",
        &"// linha\n".repeat(TETO_DE_LINHAS + 1),
    );

    let erro = modulos_acima_do_teto(&pasta.0, TETO_DE_LINHAS).expect_err("teto deveria reprovar");
    assert!(erro.contains("dominio/grande.rs (301 linhas)"), "{erro}");
    assert!(!erro.contains("dominio/ok.rs"), "{erro}");
}
