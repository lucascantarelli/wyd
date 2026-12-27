use std::path::PathBuf;

use crate::adapters;
use crate::canal::{caminho_eventos, marcas_de_linha, resumo_status};
use crate::sessao::*;

#[test]
fn le_estado_da_sessao() {
    let pares = estado_de_linha(
            "{\"pid\":7,\"listen\":\"127.0.0.1:5555\",\"control\":\"127.0.0.1:5556\",\"capture\":\"C:\\cap\\capture.wydcap\"}",
        );
    assert_eq!(campo(&pares, "pid").as_deref(), Some("7"));
    assert_eq!(campo(&pares, "control").as_deref(), Some("127.0.0.1:5556"));
    assert!(campo(&pares, "ausente").is_none());
}

#[test]
fn reconhece_flag_de_dois_canais() {
    assert!(dois_canais_pedido(&[
        "wyd-captura".into(),
        "start".into(),
        "--dois-canais".into()
    ]));
    assert!(!dois_canais_pedido(&["wyd-captura".into(), "start".into()]));
}

#[test]
fn le_status_vivo_do_canal_de_controle() {
    let linha = concat!(
        "{\"event\":\"status\",\"state\":\"proxying\",\"client_connected\":true,",
        "\"bytes_c2s\":4,\"bytes_s2c\":9,\"records\":6,",
        "\"marks\":[\"capture_start\",\"client_connected\"],",
        "\"elapsed_ms\":1200,\"session_id\":\"s1\",\"capture\":\"C:\\cap\\capture.wydcap\"}"
    );
    assert_eq!(
        resumo_status(linha),
        "state=proxying client=true c2s=4 s2c=9 records=6 elapsed_ms=1200 \
             marks=capture_start,client_connected"
    );
    assert_eq!(
        marcas_de_linha("{\"event\":\"status\",\"state\":\"closed\"}"),
        Vec::<String>::new()
    );
}

#[test]
fn desfaz_escape_de_caminho_do_windows() {
    assert_eq!(
        json_unesc(r"C:\\cap\\capture.wydcap"),
        r"C:\cap\capture.wydcap"
    );
    assert_eq!(json_unesc("127.0.0.1:5555"), "127.0.0.1:5555");
}

#[test]
fn encontra_o_arquivo_de_eventos_da_sessao() {
    let dir = std::env::temp_dir().join(format!("wyd-captura-estado-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let args = vec![
        "wyd-captura".to_string(),
        "status".to_string(),
        "--session-dir".to_string(),
        dir.display().to_string(),
    ];
    assert!(caminho_eventos(&args).is_none());
    std::fs::write(dir.join("events.jsonl"), "").unwrap();
    let achado = caminho_eventos(&args).unwrap();
    assert!(achado.ends_with("events.jsonl"));
    assert!(achado.starts_with(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn exige_caminho_de_sessao() {
    let args = vec!["wyd-captura".to_string(), "stop".to_string()];
    assert!(dir_sessao(&args).is_err());
    let sessao = std::env::temp_dir().join("wyd-captura-sessao").join("s1");
    let args = vec![
        "wyd-captura".to_string(),
        "stop".to_string(),
        "--session-dir".to_string(),
        sessao.display().to_string(),
    ];
    let dir = dir_sessao(&args).unwrap();
    assert!(dir.ends_with("s1"));
}

#[test]
fn hash_cliente_mede_tamanho_e_sha() {
    let dir = std::env::temp_dir().join(format!("wyd-captura-hash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let caminho = dir.join("WYD.exe");
    std::fs::write(&caminho, b"build-7662").unwrap();

    let (sha, tamanho) = hash_cliente(&caminho).unwrap();
    assert_eq!(tamanho, 10);
    assert_eq!(sha.len(), 64);
    assert!(sha.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(hash_cliente(&dir.join("ausente.exe")).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn estado_da_sessao_publica_os_campos_do_contrato() {
    let preparo = adapters::Preparo {
        client_dir: PathBuf::from("/cliente"),
        backup_dir: PathBuf::from("/cap/s1/originais"),
        serverlist_sha256_antes: "a1".into(),
        serverlist_sha256_depois: "d1".into(),
        sn_sha256_antes: "a2".into(),
        sn_sha256_depois: "d2".into(),
    };
    let json = estado_da_sessao(&EstadoDaSessao {
        pid: 7,
        listen: "127.0.0.1:8281",
        controle: "127.0.0.1:5556",
        captura: "/cap/s1/capture.wydcap",
        eventos: "/cap/s1/events.jsonl",
        sessao: "s1",
        cliente: "/cliente/WYD.exe",
        sha_antes: "abc123",
        tamanho: 42,
        peer: "127.0.0.1:9000",
        peer_pid: 99,
        peer_spawned: true,
        operador: "op",
        cenario: "A1",
        inicio_utc: "2026-12-04T15:00:00Z",
        adaptador: adapters::ADAPTADOR,
        preparo: Some(&preparo),
    });

    let pares = estado_de_linha(&json);
    assert_eq!(campo(&pares, "pid").as_deref(), Some("7"));
    assert_eq!(campo(&pares, "control").as_deref(), Some("127.0.0.1:5556"));
    assert_eq!(
        campo(&pares, "capture").as_deref(),
        Some("/cap/s1/capture.wydcap")
    );
    assert_eq!(campo(&pares, "peer_pid").as_deref(), Some("99"));
    assert_eq!(campo(&pares, "peer_spawned").as_deref(), Some("true"));
    assert_eq!(
        campo(&pares, "adapter").as_deref(),
        Some(adapters::ADAPTADOR)
    );
    assert_eq!(campo(&pares, "client_dir").as_deref(), Some("/cliente"));
    assert_eq!(
        campo(&pares, "backup").as_deref(),
        Some("/cap/s1/originais")
    );
    assert_eq!(
        campo(&pares, "serverlist_sha256_depois").as_deref(),
        Some("d1")
    );
    assert_eq!(campo(&pares, "sn_sha256_antes").as_deref(), Some("a2"));
    // O caminho gravado passa por `json_str` e volta por `json_unesc`.
    assert_eq!(
        json_unesc(&campo(&pares, "client").unwrap()),
        "/cliente/WYD.exe"
    );
}

#[test]
fn estado_da_sessao_sem_adaptador_deixa_campos_vazios() {
    let json = estado_da_sessao(&EstadoDaSessao {
        pid: 1,
        listen: "127.0.0.1:8281",
        controle: "127.0.0.1:5556",
        captura: "/cap/capture.wydcap",
        eventos: "/cap/events.jsonl",
        sessao: "sessao",
        cliente: "",
        sha_antes: "",
        tamanho: 0,
        peer: "127.0.0.1:9000",
        peer_pid: 0,
        peer_spawned: false,
        operador: "operador",
        cenario: "A1",
        inicio_utc: "2026-12-04T15:00:00Z",
        adaptador: "",
        preparo: None,
    });
    let pares = estado_de_linha(&json);
    assert_eq!(campo(&pares, "peer_spawned").as_deref(), Some("false"));
    assert_eq!(campo(&pares, "adapter").as_deref(), Some(""));
    assert_eq!(campo(&pares, "client_dir").as_deref(), Some(""));
    assert_eq!(campo(&pares, "sn_sha256_depois").as_deref(), Some(""));
}
