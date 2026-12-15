//! Contrato das camadas internas: domínio puro, aplicação sem adaptador e portas sem borda.

use std::path::{Path, PathBuf};

fn dominio() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/dominio")
}

#[test]
fn dominio_tem_os_cinco_modulos_e_o_indice() {
    let dir = dominio();
    for arquivo in [
        "mod.rs",
        "canal.rs",
        "sessao.rs",
        "login.rs",
        "controle.rs",
        "entrega.rs",
    ] {
        assert!(
            dir.join(arquivo).is_file(),
            "módulo de domínio ausente: {arquivo}"
        );
    }
}

#[test]
fn dominio_nao_usa_ambiente_socket_banco_ou_runtime() {
    let dir = dominio();
    let mut arquivos: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("lê src/dominio")
        .filter_map(Result::ok)
        .map(|entrada| entrada.path())
        .filter(|caminho| caminho.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    arquivos.sort();
    assert!(!arquivos.is_empty(), "nenhum arquivo .rs em src/dominio");

    for caminho in arquivos {
        let texto = std::fs::read_to_string(&caminho).expect("lê módulo de domínio");
        for proibido in [
            "tokio",
            "sqlx",
            "std::env",
            "env::var",
            "std::net",
            "std::fs",
            "TcpListener",
            "TcpStream",
            "PgPool",
        ] {
            assert!(
                !texto.contains(proibido),
                "{} contém dependência de borda: {proibido}",
                caminho.display()
            );
        }
    }
}

fn modulos_rs(dir: &Path) -> Vec<PathBuf> {
    let mut arquivos: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|erro| panic!("lê {}: {erro}", dir.display()))
        .filter_map(Result::ok)
        .map(|entrada| entrada.path())
        .filter(|caminho| caminho.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    arquivos.sort();
    arquivos
}

fn producao(texto: &str) -> &str {
    texto.split("#[cfg(test)]").next().unwrap_or(texto)
}

#[test]
fn aplicacao_e_porta_tem_os_modulos_do_plano() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (pasta, modulos) in [
        (
            "aplicacao",
            &[
                "mod.rs",
                "autenticar_conta.rs",
                "executar_controle.rs",
                "drenar_entrega.rs",
                "publicar_status.rs",
            ][..],
        ),
        (
            "porta",
            &[
                "mod.rs",
                "contas.rs",
                "repositorio_entrega.rs",
                "controle.rs",
                "relogio.rs",
                "metricas.rs",
            ][..],
        ),
    ] {
        for modulo in modulos {
            assert!(
                raiz.join(pasta).join(modulo).is_file(),
                "módulo ausente: {pasta}/{modulo}"
            );
        }
    }
}

#[test]
fn aplicacao_nao_conhece_adapter_listener_ou_banco() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/aplicacao");
    let arquivos = modulos_rs(&dir);
    assert!(!arquivos.is_empty(), "nenhum arquivo .rs em src/aplicacao");
    for caminho in arquivos {
        let texto = std::fs::read_to_string(&caminho).expect("lê módulo de aplicação");
        let codigo = producao(&texto);
        for proibido in [
            "tokio",
            "sqlx",
            "std::env",
            "env::var",
            "std::net",
            "std::fs",
            "TcpListener",
            "TcpStream",
            "PgPool",
            "crate::login",
            "crate::control",
            "crate::delivery",
            "crate::health",
            "crate::metrics",
            "crate::status",
        ] {
            assert!(
                !codigo.contains(proibido),
                "{} contém borda proibida na aplicação: {proibido}",
                caminho.display()
            );
        }
    }
}

#[test]
fn porta_nao_expoe_sqlx_socket_ambiente_ou_token() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/porta");
    let arquivos = modulos_rs(&dir);
    assert!(!arquivos.is_empty(), "nenhum arquivo .rs em src/porta");
    for caminho in arquivos {
        let texto = std::fs::read_to_string(&caminho).expect("lê módulo de porta");
        for proibido in [
            "sqlx",
            "tokio",
            "std::env",
            "env::var",
            "std::net",
            "std::fs",
            "TcpListener",
            "TcpStream",
            "PgPool",
            "token",
        ] {
            assert!(
                !texto.contains(proibido),
                "{} expõe borda proibida na porta: {proibido}",
                caminho.display()
            );
        }
    }
}
