//! Contrato da árvore da R4: adaptadores, infra, bootstrap e teto de 300 linhas.

use std::path::{Path, PathBuf};

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn arquivos_rs(dir: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    for entrada in entradas.filter_map(Result::ok) {
        let caminho = entrada.path();
        if caminho.is_dir() {
            arquivos_rs(&caminho, saida);
        } else if caminho.extension().is_some_and(|ext| ext == "rs") {
            saida.push(caminho);
        }
    }
}

#[test]
fn adaptador_tem_os_modulos_da_r4() {
    let raiz = src();
    for relativo in [
        "adaptador/mod.rs",
        "adaptador/entrada/mod.rs",
        "adaptador/entrada/cpsock/mod.rs",
        "adaptador/entrada/cpsock/servidor.rs",
        "adaptador/entrada/cpsock/leitura.rs",
        "adaptador/entrada/cpsock/resposta.rs",
        "adaptador/entrada/cpsock/testes.rs",
        "adaptador/entrada/http/mod.rs",
        "adaptador/entrada/http/saude.rs",
        "adaptador/entrada/http/controle.rs",
        "adaptador/entrada/http/metricas.rs",
        "adaptador/saida/mod.rs",
        "adaptador/saida/arquivo/mod.rs",
        "adaptador/saida/arquivo/contas.rs",
        "adaptador/saida/memoria/mod.rs",
        "adaptador/saida/memoria/controle.rs",
        "adaptador/saida/postgres/mod.rs",
        "adaptador/saida/postgres/entrega.rs",
        "adaptador/captura/mod.rs",
        "adaptador/captura/ecap/mod.rs",
        "adaptador/captura/ecap/config.rs",
        "adaptador/captura/ecap/tipos.rs",
        "adaptador/captura/ecap/escuta.rs",
        "adaptador/captura/ecap/sessao.rs",
        "adaptador/captura/ecap/relatorio.rs",
        "adaptador/captura/ecap/tempo.rs",
        "adaptador/captura/ecap/hash.rs",
        "adaptador/captura/ecap/wydcap/mod.rs",
        "adaptador/captura/ecap/wydcap/formato.rs",
        "adaptador/captura/ecap/wydcap/gravador.rs",
        "adaptador/captura/ecap/wydcap/leitura.rs",
        "adaptador/captura/ecap/wydcap/testes.rs",
        "adaptador/captura/peer/mod.rs",
        "infra/mod.rs",
        "infra/log.rs",
        "infra/metricas.rs",
        "bootstrap/mod.rs",
        "bootstrap/configuracao.rs",
        "bootstrap/composicao.rs",
        "bootstrap/contas.rs",
        "bootstrap/processo.rs",
        "bootstrap/servicos.rs",
    ] {
        assert!(
            raiz.join(relativo).is_file(),
            "módulo da R4 ausente: {relativo}"
        );
    }
    for antigo in [
        "login",
        "control",
        "health",
        "metrics",
        "delivery",
        "capture",
        "peer",
        "composition",
        "observability",
    ] {
        assert!(
            !raiz.join(antigo).exists(),
            "módulo antigo ainda existe em src/: {antigo}"
        );
    }
}

#[test]
fn composicao_liga_o_wyd_core() {
    let cargo = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("lê Cargo.toml");
    assert!(
        cargo.contains("wyd-core = { path = \"../wyd-core\" }"),
        "wyd-core não declarado no Cargo.toml"
    );
    let composicao = std::fs::read_to_string(src().join("bootstrap/composicao.rs"))
        .expect("lê bootstrap/composicao.rs");
    assert!(
        composicao.contains("Simulacao::nova"),
        "bootstrap/composicao não instancia a simulação do core"
    );
}

#[test]
fn composicao_liga_o_wyd_sim() {
    let cargo = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("lê Cargo.toml");
    assert!(
        cargo.contains("wyd-sim = { path = \"../wyd-sim\" }"),
        "wyd-sim não declarado no Cargo.toml"
    );
    let mundo = std::fs::read_to_string(src().join("bootstrap/composicao/mundo.rs"))
        .expect("lê bootstrap/composicao/mundo.rs");
    assert!(
        mundo.contains("wyd_sim::movement") && mundo.contains("TERRENO_NEUTRO_BPS"),
        "MotorDoCanal não consome o deslocamento do wyd-sim"
    );
}

fn modulos_acima_do_teto(raiz: &Path, teto: usize) -> Result<(), String> {
    let mut arquivos = Vec::new();
    arquivos_rs(raiz, &mut arquivos);
    arquivos.sort();
    if arquivos.is_empty() {
        return Err(format!("nenhum .rs em {}", raiz.display()));
    }
    let mut acima = Vec::new();
    for caminho in arquivos {
        let texto = std::fs::read_to_string(&caminho)
            .map_err(|erro| format!("lê {}: {erro}", caminho.display()))?;
        let linhas = texto.lines().count();
        if linhas > teto {
            let relativo = caminho
                .strip_prefix(raiz)
                .unwrap_or(&caminho)
                .to_string_lossy()
                .replace('\\', "/");
            acima.push(format!("{relativo} ({linhas} linhas)"));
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
        let caminho =
            std::env::temp_dir().join(format!("wyd-server-{}-{nome}", std::process::id()));
        let _ = std::fs::remove_dir_all(&caminho);
        std::fs::create_dir_all(&caminho).expect("cria pasta temporária");
        Self(caminho)
    }
}

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn nenhum_modulo_passou_de_300_linhas() {
    modulos_acima_do_teto(&src(), 300).unwrap_or_else(|erro| panic!("{erro}"));
}

#[test]
fn guarda_de_teto_reprova_pelo_nome_do_modulo() {
    let pasta = PastaTemporaria::nova("teto");
    std::fs::create_dir_all(pasta.0.join("dominio")).expect("cria dominio");
    std::fs::write(pasta.0.join("dominio/ok.rs"), "// ok\n".repeat(300))
        .expect("escreve módulo no limite");
    std::fs::write(pasta.0.join("dominio/grande.rs"), "// linha\n".repeat(301))
        .expect("escreve módulo acima do teto");

    let erro = modulos_acima_do_teto(&pasta.0, 300).expect_err("teto deveria reprovar");
    assert!(erro.contains("dominio/grande.rs (301 linhas)"), "{erro}");
    assert!(!erro.contains("dominio/ok.rs"), "{erro}");
}
