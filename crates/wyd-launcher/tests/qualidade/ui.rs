//! Fronteira da UI: só `wyd-launcher::api` e nenhuma decisão de confiança ou patch.

use std::path::Path;

use super::apoio::{arquivos_rust, relativo};

fn contem_proibido(codigo: &str, proibido: &str) -> bool {
    codigo.match_indices(proibido).any(|(posicao, _)| {
        let antes = codigo[..posicao].chars().next_back();
        !antes.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

#[test]
fn ui_so_importa_a_api_fina_e_nao_decide_confianca_nem_patch() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ui = raiz.join("../wyd-launcher-ui/src");
    let arquivos = arquivos_rust(&ui);
    assert!(!arquivos.is_empty(), "esperava fontes da UI");
    let proibidos = [
        "TrustStore",
        "verify::",
        "patch::aplicar",
        "FonteHttp",
        "config_jogo",
        "manifest::",
        "signature::",
        "http::",
        "jogo::",
        "sha256_hex",
    ];
    let mut texto = String::new();
    for arquivo in arquivos {
        let nome = relativo(raiz, &arquivo);
        let conteudo = std::fs::read_to_string(&arquivo).expect("ler fonte da UI");
        for (numero, linha) in conteudo.lines().enumerate() {
            let codigo = linha.trim();
            if codigo.starts_with("//") {
                continue;
            }
            for proibido in proibidos {
                assert!(
                    !contem_proibido(codigo, proibido),
                    "{nome}:{} usa `{proibido}`: {codigo}",
                    numero + 1
                );
            }
        }
        texto.push_str(&conteudo);
        texto.push('\n');
    }
    assert!(
        texto.contains("Api::local_com_chaves_publicas"),
        "a UI deve obter a API local com as chaves embutidas"
    );
    assert!(
        texto.contains("preparar_atualizacao") && texto.contains("aplicar_atualizacao"),
        "a atualização deve passar pela API fina"
    );
}
