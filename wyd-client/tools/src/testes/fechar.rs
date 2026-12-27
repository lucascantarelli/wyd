use super::*;
use crate::adapters;
use crate::fechar::{encerrar_sessao, fechar_sessao, restaurar};
use crate::sessao::{hash_cliente, json_str};
use crate::start::fechar_quando_o_ecap_sair;

#[test]
fn fechar_sessao_grava_sha256_e_ficha() {
    use wyd_server::adaptador::captura::ecap::{wydcap, Cabecalho, Gravador};

    let dir = std::env::temp_dir().join(format!("wyd-captura-ficha-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cliente = dir.join("WYD.exe");
    std::fs::write(&cliente, b"build-7662").unwrap();
    let (sha, tamanho) = hash_cliente(&cliente).unwrap();

    let caminho = dir.join("capture.wydcap");
    let cabecalho = Cabecalho {
        session_id: "s1".into(),
        scenario: "A1".into(),
        started_at_utc: "2026-12-03T00:00:00Z".into(),
        client_path: cliente.display().to_string(),
        client_sha256: sha.clone(),
        client_size: tamanho,
        ecap_version: "0.1.0".into(),
        peer_kind: "A".into(),
        peer_endpoint: "127.0.0.1:9000".into(),
        listen_endpoint: "127.0.0.1:1234".into(),
        operator: "op".into(),
        capture_tool_version: "0.1.0".into(),
    };
    let mut g = Gravador::criar(&caminho, &cabecalho).unwrap();
    g.marca("capture_start").unwrap();
    g.dado(wydcap::DIR_C2S, b"a").unwrap();
    g.dado(wydcap::DIR_S2C, b"b").unwrap();
    g.marca("handshake_end").unwrap();
    g.marca("capture_stop").unwrap();
    g.fim(true, "stop", &sha).unwrap();
    drop(g);

    let estado_json = format!(
        concat!(
            "{{\"capture\":\"{}\",\"client\":\"{}\",\"client_sha256\":\"{}\",",
            "\"peer\":\"127.0.0.1:9000\",\"operator\":\"op\",",
            "\"scenario\":\"A1\",\"started_at_utc\":\"2026-12-04T15:00:00Z\",",
            "\"session_id\":\"s1\"}}"
        ),
        json_str(&caminho.display().to_string()),
        json_str(&cliente.display().to_string()),
        sha
    );
    std::fs::write(dir.join("cli-state.json"), estado_json).unwrap();

    let args = vec![
        "wyd-captura".to_string(),
        "stop".to_string(),
        "--session-dir".to_string(),
        dir.display().to_string(),
    ];
    fechar_sessao(&args).unwrap();

    let sha_gravado = std::fs::read_to_string(dir.join("capture.sha256")).unwrap();
    assert!(sha_gravado.starts_with(&sha_arquivo(&caminho).unwrap()));
    assert!(sha_gravado.contains("capture.wydcap"));

    let ficha = std::fs::read_to_string(dir.join("ficha.md")).unwrap();
    for esperado in [
        "sessão s1",
        &sha[..],
        "| `client_changed` | false |",
        "handshake_end",
        "capture_start, handshake_end, capture_stop",
        "| Início (UTC) | 2026-12-04T15:00:00Z |",
        "## Passos do operador (preencher)",
        "| `handshake_end` |  |  |",
        "segunda leitura",
    ] {
        assert!(ficha.contains(esperado), "faltou {esperado:?} em:\n{ficha}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn restore_repoe_o_cliente_da_sessao() {
    let dir = std::env::temp_dir().join(format!("wyd-captura-restore-ok-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cliente_dir = cliente_para_adaptar(&dir);
    let original = sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap();
    adapters::preparar(&cliente_dir, &dir.join("originais"), "127.0.0.1").unwrap();
    std::fs::write(
        dir.join("cli-state.json"),
        format!(
            "{{\"client_dir\":\"{}\"}}",
            json_str(&cliente_dir.display().to_string())
        ),
    )
    .unwrap();

    restaurar(&args_da_sessao(&dir, "restore")).unwrap();
    assert_eq!(
        sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
        original
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stop_restaura_serverlist_e_sn_do_backup() {
    let dir = std::env::temp_dir().join(format!("wyd-captura-restaura-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cliente_dir = cliente_para_adaptar(&dir);
    let original = sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap();
    let original_sn = sha_arquivo(&cliente_dir.join("sn.bin")).unwrap();

    let p = adapters::preparar(&cliente_dir, &dir.join("originais"), "127.0.0.1").unwrap();
    assert_ne!(
        sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
        original,
        "o adaptador precisa ter mudado o serverlist"
    );
    sessao_capturada(&dir, &cliente_dir, "127.0.0.1:1");

    fechar_sessao(&args_da_sessao(&dir, "stop")).unwrap();

    assert_eq!(
        sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
        original
    );
    assert_eq!(
        sha_arquivo(&cliente_dir.join("sn.bin")).unwrap(),
        original_sn
    );
    assert_eq!(p.serverlist_sha256_antes, original);
    let ficha = std::fs::read_to_string(dir.join("ficha.md")).unwrap();
    assert!(
        ficha.contains("| Restauração automática | sim: serverlist.bin, sn.bin |"),
        "faltou a restauração na ficha:\n{ficha}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn timeout_do_ecap_fecha_e_restaura_o_cliente() {
    // Timeout (`sem_cliente`) = ECAP encerra sozinho, sem `stop`: o `start` tem de fechar a
    // sessão e repor os originais, senão o backup da sessão seguinte nasce do arquivo adaptado.
    let dir = std::env::temp_dir().join(format!("wyd-captura-timeout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cliente_dir = cliente_para_adaptar(&dir);
    let original = sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap();
    let original_sn = sha_arquivo(&cliente_dir.join("sn.bin")).unwrap();

    adapters::preparar(&cliente_dir, &dir.join("originais"), "127.0.0.1").unwrap();
    assert_ne!(
        sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
        original,
        "o adaptador precisa ter mudado o serverlist"
    );
    sessao_capturada(&dir, &cliente_dir, "127.0.0.1:1");

    let mut filho = filho_que_encerra();
    fechar_quando_o_ecap_sair(&mut filho, &args_da_sessao(&dir, "start")).unwrap();

    assert_eq!(
        sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
        original,
        "o fechamento por timeout tem de repor o hash de antes"
    );
    assert_eq!(
        sha_arquivo(&cliente_dir.join("sn.bin")).unwrap(),
        original_sn
    );
    let ficha = std::fs::read_to_string(dir.join("ficha.md")).unwrap();
    assert!(
        ficha.contains("| Restauração automática | sim: serverlist.bin, sn.bin |"),
        "faltou a restauração na ficha:\n{ficha}"
    );
    assert!(dir.join("capture.sha256").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn abort_restaura_o_cliente_mesmo_sem_ecap() {
    let dir = std::env::temp_dir().join(format!("wyd-captura-abort-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cliente_dir = cliente_para_adaptar(&dir);
    let original = sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap();
    adapters::preparar(&cliente_dir, &dir.join("originais"), "127.0.0.1").unwrap();

    // Porta loopback que ninguém escuta: o canal de controle está morto, como depois de uma queda.
    let porta = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    sessao_capturada(&dir, &cliente_dir, &format!("127.0.0.1:{porta}"));

    let erro = encerrar_sessao(&args_da_sessao(&dir, "abort"), "abort").unwrap_err();
    assert!(erro.contains("ECAP"), "erro inesperado: {erro}");
    assert_eq!(
        sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
        original,
        "abort sem ECAP ainda precisa repor o serverlist"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
