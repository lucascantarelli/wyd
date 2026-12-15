//! Contrato de importação entre camadas — `wyd-server`.
//!
//! O código de produção de cada camada só pode citar caminhos `crate::...` da própria camada
//! ou das camadas internas permitidas: `dominio` não importa nada; `aplicacao` importa
//! `dominio`/`porta`; `porta` importa `dominio`; `infra` importa `porta`; `adaptador` importa
//! `adaptador`/`aplicacao`/`dominio`/`infra`/`porta`/`status`; `status.rs` importa `aplicacao`;
//! `bootstrap` é a raiz de composição; `main.rs` usa `wyd_server::bootstrap` e os binários usam
//! `wyd_server::adaptador`. Comentários ficam fora da leitura e blocos `#[cfg(test)]` ficam fora
//! da guarda de produção.

use std::fs;
use std::path::{Path, PathBuf};

fn arquivos_rs(dir: &Path, saida: &mut Vec<PathBuf>) -> Result<(), String> {
    let entradas = fs::read_dir(dir).map_err(|erro| format!("lê {}: {erro}", dir.display()))?;
    for entrada in entradas.filter_map(Result::ok) {
        let caminho = entrada.path();
        if caminho.is_dir() {
            arquivos_rs(&caminho, saida)?;
        } else if caminho.extension().is_some_and(|ext| ext == "rs") {
            saida.push(caminho);
        }
    }
    Ok(())
}

fn producao(texto: &str) -> &str {
    texto.split("#[cfg(test)]").next().unwrap_or(texto)
}

fn raizes(codigo: &str, prefixo: &str) -> Vec<String> {
    let mut encontradas = Vec::new();
    for linha in codigo.lines() {
        let sem_comentario = linha.split("//").next().unwrap_or(linha);
        let mut resto = sem_comentario;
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

fn regra_de(relativo: &str) -> Result<Option<&'static [&'static str]>, String> {
    let primeiro = relativo.split('/').next().unwrap_or(relativo);
    let permitidas: &'static [&'static str] = match primeiro {
        "lib.rs" => return Ok(None),
        "dominio" => &[],
        "aplicacao" => &["dominio", "porta"],
        "porta" => &["dominio"],
        "infra" => &["porta"],
        "status.rs" => &["aplicacao"],
        "lifecycle" => &[],
        "adaptador" => &[
            "adaptador",
            "aplicacao",
            "dominio",
            "infra",
            "porta",
            "status",
        ],
        "bootstrap" => &[
            "adaptador",
            "aplicacao",
            "bootstrap",
            "dominio",
            "infra",
            "lifecycle",
            "porta",
            "status",
        ],
        "main.rs" => &["bootstrap"],
        "bin" => &["adaptador"],
        outro => return Err(format!("camada sem regra de importação: {outro}")),
    };
    Ok(Some(permitidas))
}

fn publicas_permitidas(relativo: &str) -> &'static [&'static str] {
    match relativo.split('/').next() {
        Some("main.rs") => &["bootstrap"],
        Some("bin") => &["adaptador"],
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
    let mut arquivos = Vec::new();
    arquivos_rs(raiz, &mut arquivos)?;
    arquivos.sort();
    if arquivos.is_empty() {
        return Err(format!("nenhum .rs em {}", raiz.display()));
    }
    let mut violacoes = Vec::new();
    for caminho in arquivos {
        let relativo = caminho
            .strip_prefix(raiz)
            .unwrap_or(&caminho)
            .to_string_lossy()
            .replace('\\', "/");
        let Some(permitidas) = regra_de(&relativo)? else {
            continue;
        };
        let texto =
            fs::read_to_string(&caminho).map_err(|erro| format!("lê {relativo}: {erro}"))?;
        let codigo = producao(&texto);
        for importada in raizes(codigo, "crate::") {
            if !permitidas.contains(&importada.as_str()) {
                violacoes.push(format!(
                    "{relativo}: importa crate::{importada} (permitido: {})",
                    listar(permitidas)
                ));
            }
        }
        let publicas = publicas_permitidas(&relativo);
        for importada in raizes(codigo, "wyd_server::") {
            if !publicas.contains(&importada.as_str()) {
                violacoes.push(format!(
                    "{relativo}: importa wyd_server::{importada} (permitido: {})",
                    listar(publicas)
                ));
            }
        }
    }
    violacoes.sort();
    violacoes.dedup();
    Ok(violacoes)
}

struct PastaTemporaria(PathBuf);

impl PastaTemporaria {
    fn nova(nome: &str) -> Self {
        let caminho =
            std::env::temp_dir().join(format!("wyd-server-{}-{nome}", std::process::id()));
        let _ = fs::remove_dir_all(&caminho);
        fs::create_dir_all(&caminho).expect("cria pasta temporária");
        Self(caminho)
    }
}

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn camadas_so_importam_para_dentro() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let violacoes = violacoes_de_importacao(&raiz).expect("lê src");
    assert!(
        violacoes.is_empty(),
        "importações fora da camada:\n{}",
        violacoes.join("\n")
    );
}

#[test]
fn guarda_de_importacao_reprova_modulo_fora_da_camada() {
    let pasta = PastaTemporaria::nova("importacao");
    fs::create_dir_all(pasta.0.join("dominio")).expect("cria dominio");
    fs::create_dir_all(pasta.0.join("aplicacao")).expect("cria aplicacao");
    fs::write(
        pasta.0.join("dominio/invadido.rs"),
        "use crate::adaptador::entrada::http::controle::Controle;\n",
    )
    .expect("escreve módulo inválido");
    fs::write(
        pasta.0.join("aplicacao/ok.rs"),
        "use crate::dominio::canal::Canal;\n",
    )
    .expect("escreve módulo válido");

    let violacoes = violacoes_de_importacao(&pasta.0).expect("analisa árvore");
    assert_eq!(violacoes.len(), 1, "{violacoes:?}");
    assert!(
        violacoes[0].contains("dominio/invadido.rs"),
        "{violacoes:?}"
    );
    assert!(violacoes[0].contains("crate::adaptador"), "{violacoes:?}");
    assert!(!violacoes.iter().any(|v| v.contains("aplicacao/ok.rs")));
}
