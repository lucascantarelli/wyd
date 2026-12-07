//! Verificação do manifesto real do patch da `0.1.0` — `LCLI-02` (2026-11-25, opção A).
//!
//! O manifesto medido fica em `planejamento-0.1.0/wyd-launcher/docs/specs/patch-1.0.0.json`
//! e aponta para os três arquivos de tabela de strings do cliente. A árvore do cliente é
//! ignorada pelo git (`wyd-client/files/`), então o teste é **condicional**: onde a árvore
//! não existe — CI, máquina limpa — ele imprime o motivo e passa sem medir; onde existe,
//! ele mede os bytes reais. O `sha256` do manifesto foi medido em 2026-11-25.

use std::fs;
use std::path::{Path, PathBuf};

use wyd_launcher::manifest::Manifest;
use wyd_launcher::patch::{aplicar, FonteDeDiretorio};
use wyd_launcher::verify;

fn raiz_do_repositorio() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn manifesto_do_patch() -> PathBuf {
    raiz_do_repositorio().join("planejamento-0.1.0/wyd-launcher/docs/specs/patch-1.0.0.json")
}

fn arvore_do_cliente() -> PathBuf {
    raiz_do_repositorio().join("wyd-client/files")
}

#[test]
fn manifesto_do_patch_e_valido() {
    let texto = fs::read_to_string(manifesto_do_patch()).expect("ler manifesto do patch");
    let manifesto = Manifest::from_json(&texto).expect("manifesto do patch válido");

    assert_eq!(manifesto.version, "1.0.0");
    assert_eq!(manifesto.channel, "stable");
    assert_eq!(manifesto.files.len(), 3);
}

#[test]
fn patch_do_1_0_0_aplica_na_copia_sem_quebrar_o_cliente() {
    // `WYDCLI-F1`: o DoD pede "patch aplica sem quebrar cliente". A árvore do cliente é
    // ignorada pelo git, então o teste é condicional: onde ela não existe, a aplicação é
    // medida só pela conferência sintética de `patch.rs`.
    let arvore = arvore_do_cliente();
    if !arvore.is_dir() {
        eprintln!("wyd-client/files ausente: aplicação do patch real não medida nesta máquina");
        return;
    }

    let texto = fs::read_to_string(manifesto_do_patch()).expect("ler manifesto do patch");
    let manifesto = Manifest::from_json(&texto).expect("manifesto do patch válido");

    let destino = std::env::temp_dir().join(format!("wyd-patch-1.0.0-{}", std::process::id()));
    let _ = fs::remove_dir_all(&destino);
    fs::create_dir_all(&destino).expect("criar destino temporário");

    let mut fonte = FonteDeDiretorio::new(arvore.clone());
    let aplicado = aplicar(&manifesto, &mut fonte, &destino).expect("aplicar patch real");
    assert_eq!(aplicado.caminhos.len(), manifesto.files.len());
    assert!(!aplicado.is_empty());

    // O arquivo aplicado tem de ser byte a byte o que o manifesto declara: nenhum truncamento,
    // nenhum `.wyd-bak` sobrando na raiz do cliente.
    for arquivo in &manifesto.files {
        let escrito = fs::read(destino.join(&arquivo.path)).expect("ler arquivo aplicado");
        let original = fs::read(arvore.join(&arquivo.path)).expect("ler arquivo do cliente");
        assert_eq!(escrito, original, "conteúdo divergente em {}", arquivo.path);
        assert_eq!(escrito.len() as u64, arquivo.size);
        assert!(
            !destino.join(format!("{}.wyd-bak", arquivo.path)).exists(),
            "backup sobrando para {}",
            arquivo.path
        );
    }

    // A conferência do consumidor (o launcher) também precisa aceitar a árvore resultante.
    let relatorio = verify(&manifesto, &destino).expect("verificar árvore aplicada");
    assert!(
        relatorio.is_ok(),
        "divergências: {:?}",
        relatorio.divergences
    );
    assert_eq!(relatorio.checked, manifesto.files.len());

    let _ = fs::remove_dir_all(&destino);
}

#[test]
fn manifesto_do_patch_confere_com_a_arvore_local() {
    let raiz = arvore_do_cliente();
    if !raiz.is_dir() {
        eprintln!("wyd-client/files ausente: verificação do patch real não medida nesta máquina");
        return;
    }

    let texto = fs::read_to_string(manifesto_do_patch()).expect("ler manifesto do patch");
    let manifesto = Manifest::from_json(&texto).expect("manifesto do patch válido");

    let relatorio = verify(&manifesto, &raiz).expect("verificar patch");

    assert_eq!(relatorio.checked, 3);
    assert!(
        relatorio.is_ok(),
        "divergências: {:?}",
        relatorio.divergences
    );
}
