//! Superfície pública da API: texto dos erros, estado do manifesto e wrappers de processo.
//!
//! Estes casos cobrem o que a janela consome da `Api` sem WebView: classificação do manifesto
//! local, selo textual e recusa de arquivo fora da build 7662.

use std::fs;

use wyd_launcher::api::{
    executar_cliente_ajustado, restaurar_ajuste_pendente, Api, ManifestoLocal, SituacaoIntegridade,
};
use wyd_launcher::ServerlistError;

#[test]
fn erros_do_serverlist_tem_texto_estavel() {
    let casos = [
        (
            ServerlistError::TamanhoInvalido {
                esperado: 7040,
                obtido: 10,
            },
            "tamanho 10, esperado 7040",
        ),
        (
            ServerlistError::EnderecoLongo { grupo: 1, canal: 2 },
            "endereço longo em grupo 1 canal 2",
        ),
        (
            ServerlistError::GrupoForaDoIntervalo { grupo: 9 },
            "grupo 9 fora do intervalo",
        ),
        (
            ServerlistError::CanalForaDoIntervalo { canal: 10 },
            "canal 10 fora do intervalo",
        ),
        (ServerlistError::SlotInvalido(11), "slot inválido: 11"),
        (
            ServerlistError::NomeLongo { slot: 1 },
            "nome longo no slot 1",
        ),
        (ServerlistError::SemServidor(1), "identidade sem servidor.1"),
    ];
    for (erro, texto) in casos {
        assert_eq!(erro.to_string(), texto);
    }
}

#[test]
fn situacao_de_integridade_tem_texto_estavel() {
    for (situacao, texto) in [
        (SituacaoIntegridade::Ausente, "ausente"),
        (SituacaoIntegridade::Invalido, "invalido"),
        (SituacaoIntegridade::Divergente, "divergente"),
        (SituacaoIntegridade::Ok, "ok"),
    ] {
        assert_eq!(situacao.as_str(), texto);
    }
}

#[test]
fn api_local_classifica_manifestos_legado_invalido_e_ilegivel() {
    let dir = tempfile::tempdir().expect("temporário");
    let api = Api::local_com_chaves_publicas(None);
    let _ = Api::local(Vec::new());
    assert!(matches!(
        api.manifesto(dir.path()),
        ManifestoLocal::Ausente(_)
    ));

    fs::write(dir.path().join("manifest.txt"), "legado").expect("manifest.txt");
    match api.manifesto(dir.path()) {
        ManifestoLocal::Ausente(detalhe) => assert!(detalhe.contains("legado"), "{detalhe}"),
        outro => panic!("esperado Ausente(legado), veio {outro:?}"),
    }

    fs::write(dir.path().join("manifest.json"), "{ não é json").expect("manifest.json");
    let integridade = api.integridade(dir.path());
    assert_eq!(integridade.situacao, SituacaoIntegridade::Invalido);
    assert_eq!(integridade.arquivos, 0);
    assert_eq!(integridade.divergencias, 0);

    fs::write(dir.path().join("manifest.json"), [0xff, 0xfe]).expect("manifest.json inválido");
    match api.manifesto(dir.path()) {
        ManifestoLocal::Invalido(detalhe) => assert!(detalhe.contains("ilegível"), "{detalhe}"),
        outro => panic!("esperado Invalido(ilegível), veio {outro:?}"),
    }
}

#[test]
fn wrappers_ignoram_comum_e_recusam_arquivo_fora_da_build() {
    let dir = tempfile::tempdir().expect("temporário");
    let comum = dir.path().join("outro.bin");
    fs::write(&comum, b"comum").expect("arquivo comum");
    restaurar_ajuste_pendente(&comum).expect("ignora arquivo que não é WYD.exe");

    let wyd = dir.path().join("WYD.exe");
    fs::write(&wyd, b"pequeno").expect("WYD.exe falso");
    let erro = executar_cliente_ajustado(&wyd, &[], dir.path(), |_| {})
        .expect_err("recusa build desconhecida");
    assert!(erro.to_string().contains("fora da build 7662"), "{erro}");
    assert_eq!(fs::read(&wyd).expect("lê WYD.exe"), b"pequeno");
}
