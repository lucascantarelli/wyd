//! Guardas dos adaptadores (`L4`): drivers e codecs moram em `src/adaptador/`, implementam as
//! portas de `src/porta/` e não decidem confiança.
//!
//! A troca por dublês é provada em `tests/contrato/aplicacao.rs`; aqui se prova que os tipos
//! concretos satisfazem as mesmas portas e que os detalhes de driver não voltaram para as
//! fachadas nem para as camadas puras.

use std::fs;
use std::io;
use std::path::Path;
use std::time::Instant;

use super::modelo_dominio::arquivos_rust;
use wyd_launcher::adaptador::arquivo::{ArquivoLocal, FonteDeDiretorio};
use wyd_launcher::adaptador::http::FonteHttp;
use wyd_launcher::adaptador::processo::ProcessoLocal;
use wyd_launcher::adaptador::relogio::RelogioLocal;
use wyd_launcher::modelo::manifesto::FileEntry;
use wyd_launcher::porta::arquivo::Arquivo;
use wyd_launcher::porta::fonte_http::Fonte;
use wyd_launcher::porta::processo::Processo;
use wyd_launcher::porta::relogio::Relogio;

#[test]
fn adaptadores_implementam_as_portas_e_substituem_o_duble() {
    fn aceita_arquivo<T: Arquivo>() {}
    fn aceita_fonte<T: Fonte>() {}
    fn aceita_processo<T: Processo>() {}
    fn aceita_relogio<T: Relogio>() {}

    aceita_arquivo::<ArquivoLocal>();
    aceita_fonte::<FonteDeDiretorio>();
    aceita_fonte::<FonteHttp>();
    aceita_processo::<ProcessoLocal>();
    aceita_relogio::<RelogioLocal>();

    struct RelogioFixo(Instant);
    impl Relogio for RelogioFixo {
        fn agora(&self) -> Instant {
            self.0
        }
    }
    fn medir(relogio: &dyn Relogio) -> Instant {
        relogio.agora()
    }

    let marco = Instant::now();
    assert_eq!(medir(&RelogioFixo(marco)), marco);
    assert!(medir(&RelogioLocal) >= marco);

    let dir = tempfile::tempdir().expect("temporário");
    let arquivo = ArquivoLocal;
    let caminho = dir.path().join("a.bin");
    assert_eq!(arquivo.ler(&caminho).expect("lê ausente"), None);
    arquivo.escrever(&caminho, b"um").expect("escreve");
    assert!(arquivo.existe(&caminho));
    assert!(arquivo.eh_arquivo(&caminho));
    assert_eq!(arquivo.ler(&caminho).expect("lê"), Some(b"um".to_vec()));
    let origem = dir.path().join("origem.bin");
    arquivo.escrever(&origem, b"dois").expect("escreve origem");
    arquivo.substituir(&origem, &caminho).expect("substitui");
    assert_eq!(
        arquivo.ler(&caminho).expect("lê substituído"),
        Some(b"dois".to_vec())
    );
    assert!(!arquivo.existe(&origem));
    let nova_pasta = dir.path().join("sub");
    arquivo
        .criar_diretorios(&nova_pasta)
        .expect("cria diretório");
    assert!(nova_pasta.is_dir());
    let renomeado = dir.path().join("renomeado.bin");
    arquivo.renomear(&caminho, &renomeado).expect("renomeia");
    assert_eq!(arquivo.ler(&caminho).expect("lê antigo"), None);
    arquivo.remover(&renomeado).expect("remove");
    assert!(!arquivo.existe(&renomeado));

    let pacote = dir.path().join("pacote");
    fs::create_dir_all(&pacote).expect("cria pacote");
    fs::write(pacote.join("a.bin"), b"bytes").expect("fixture");
    let mut entrada = FileEntry {
        path: "a.bin".to_string(),
        size: 5,
        sha256: String::new(),
        url: None,
    };
    let mut fonte = FonteDeDiretorio::new(&pacote);
    assert_eq!(fonte.ler(&entrada).expect("lê diretório"), b"bytes");
    entrada.path = "ausente.bin".to_string();
    let erro = fonte.ler(&entrada).expect_err("arquivo ausente");
    assert_eq!(erro.kind(), io::ErrorKind::NotFound);
}

#[test]
fn detalhes_concretos_vivem_em_src_adaptador() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/adaptador");
    for relativo in [
        "http/fonte.rs",
        "arquivo/mod.rs",
        "arquivo/fonte_diretorio.rs",
        "processo/mod.rs",
        "relogio/mod.rs",
        "formato/wyt.rs",
        "formato/serverlist/mod.rs",
        "formato/serverlist/bin.rs",
        "formato/serverlist/erro.rs",
        "formato/serverlist/sn.rs",
        "formato/configuracao/mod.rs",
        "formato/configuracao/cabecalho.rs",
        "formato/configuracao/posicoes.rs",
        "formato/configuracao/trailer.rs",
    ] {
        assert!(
            raiz.join(relativo).is_file(),
            "adaptador ausente: {relativo}"
        );
    }

    let http = fs::read_to_string(raiz.join("http/fonte.rs")).expect("ler http");
    assert!(http.contains("reqwest"), "driver HTTP fora do adaptador");
    let arquivo = fs::read_to_string(raiz.join("arquivo/mod.rs")).expect("ler arquivo");
    assert!(
        arquivo.contains("fs::"),
        "driver de arquivo fora do adaptador"
    );
    let processo = fs::read_to_string(raiz.join("processo/mod.rs")).expect("ler processo");
    assert!(
        processo.contains("Command::"),
        "driver de processo fora do adaptador"
    );
    let relogio = fs::read_to_string(raiz.join("relogio/mod.rs")).expect("ler relógio");
    assert!(
        relogio.contains("Instant::now"),
        "driver de relógio fora do adaptador"
    );
    let fonte = fs::read_to_string(raiz.join("arquivo/fonte_diretorio.rs")).expect("ler fonte");
    assert!(
        fonte.contains("fs::read"),
        "driver da fonte de diretório fora do adaptador"
    );
}

#[test]
fn adaptadores_nao_decidem_confianca_nem_leem_ambiente() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/adaptador");
    let proibidos = [
        "std::env",
        "TrustStore",
        "canonicalize",
        "ed25519",
        "sha256_hex",
        "verificar_manifesto",
    ];
    let mut visitados = 0_usize;
    for arquivo in arquivos_rust(&raiz) {
        visitados += 1;
        let texto = fs::read_to_string(&arquivo).expect("ler fonte do adaptador");
        for (numero, linha) in texto.lines().enumerate() {
            let codigo = linha.trim();
            if codigo.starts_with("//") {
                continue;
            }
            for proibido in proibidos {
                assert!(
                    !codigo.contains(proibido),
                    "{}:{} usa `{proibido}`: {codigo}",
                    arquivo.display(),
                    numero + 1
                );
            }
        }
    }
    assert!(
        visitados >= 15,
        "esperava os adaptadores da L4, li {visitados} arquivos"
    );
}
