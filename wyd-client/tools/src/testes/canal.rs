use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::*;
use crate::canal::{enviar, responder, responder_com_config, status};
use crate::controle;
use crate::start::{comando_do_ecap, SessaoEcap};

#[test]
fn mark_imprime_o_ack_do_canal_de_controle() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let control = listener.local_addr().unwrap().to_string();
    let servidor = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut pedido = String::new();
        let _ = BufReader::new(&s).read_line(&mut pedido);
        s.write_all(b"ok\n").unwrap();
        pedido
    });

    let dir = std::env::temp_dir().join(format!("wyd-captura-mark-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("cli-state.json"),
        format!("{{\"control\":\"{control}\"}}"),
    )
    .unwrap();

    enviar(&args_da_sessao(&dir, "mark"), "mark capture_start").unwrap();
    assert_eq!(servidor.join().unwrap().trim_end(), "mark capture_start");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn responder_reprova_canal_de_controle_sem_resposta_no_prazo() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let control = listener.local_addr().unwrap().to_string();
    let (liberar, espera) = std::sync::mpsc::channel();
    let servidor = std::thread::spawn(move || {
        let (s, _) = listener.accept().unwrap();
        let mut pedido = String::new();
        let _ = BufReader::new(&s).read_line(&mut pedido);
        let _ = espera.recv_timeout(Duration::from_secs(2));
    });

    let dir = std::env::temp_dir().join(format!("wyd-captura-prazo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("cli-state.json"),
        format!("{{\"control\":\"{control}\"}}"),
    )
    .unwrap();

    let config = controle::ConfiguracaoControle {
        prazo_leitura: Duration::from_millis(50),
        prazo_total: Duration::from_secs(1),
        ..controle::ConfiguracaoControle::padrao()
    };
    let erro = responder_com_config(&args_da_sessao(&dir, "status"), "status", config).unwrap_err();
    assert!(erro.contains("canal de controle"), "erro: {erro}");
    assert!(erro.contains(&control), "erro: {erro}");
    assert!(erro.contains("prazo de leitura esgotado"), "erro: {erro}");
    let _ = liberar.send(());
    servidor.join().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn responder_reprova_canal_de_controle_morto() {
    let porta = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let dir = std::env::temp_dir().join(format!("wyd-captura-morto-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("cli-state.json"),
        format!("{{\"control\":\"127.0.0.1:{porta}\"}}"),
    )
    .unwrap();

    let erro = responder(&args_da_sessao(&dir, "status"), "status").unwrap_err();
    assert!(erro.contains(&porta.to_string()), "erro: {erro}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn comando_do_ecap_leva_identidade_e_enderecos() {
    let dir = PathBuf::from("/cap/s1");
    let cmd = comando_do_ecap(&SessaoEcap {
        ecap: Path::new("/bin/wyd-capture-endpoint"),
        raiz: "/cap",
        peer: "127.0.0.1:9000",
        cenario: "A1",
        sessao: "s1",
        listen: "127.0.0.1:8281",
        dir: &dir,
        cliente: "/cliente/WYD.exe",
        sha_antes: "abc123",
        tamanho: 42,
        operador: "op",
    });

    let args = argumentos(&cmd);
    assert_eq!(valor_de(&args, "--capture-root").as_deref(), Some("/cap"));
    assert_eq!(valor_de(&args, "--peer").as_deref(), Some("127.0.0.1:9000"));
    assert_eq!(valor_de(&args, "--scenario").as_deref(), Some("A1"));
    assert_eq!(valor_de(&args, "--session-id").as_deref(), Some("s1"));
    assert_eq!(
        valor_de(&args, "--listen").as_deref(),
        Some("127.0.0.1:8281")
    );
    assert_eq!(valor_de(&args, "--control").as_deref(), Some("127.0.0.1:0"));
    assert_eq!(
        valor_de(&args, "--client").as_deref(),
        Some("/cliente/WYD.exe")
    );
    assert_eq!(
        valor_de(&args, "--client-sha256").as_deref(),
        Some("abc123")
    );
    assert_eq!(valor_de(&args, "--client-size").as_deref(), Some("42"));
    assert_eq!(valor_de(&args, "--operator").as_deref(), Some("op"));
    let eventos = valor_de(&args, "--events").expect("events");
    assert!(eventos.ends_with("events.jsonl"), "events: {eventos}");
}

#[test]
fn status_le_a_linha_do_canal_de_controle() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let control = listener.local_addr().unwrap().to_string();
    let servidor = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut pedido = String::new();
        let _ = BufReader::new(&s).read_line(&mut pedido);
        s.write_all(b"{\"event\":\"status\",\"state\":\"closed\"}\n")
            .unwrap();
        pedido
    });

    let dir = std::env::temp_dir().join(format!("wyd-captura-status-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("cli-state.json"),
        format!("{{\"control\":\"{control}\"}}"),
    )
    .unwrap();

    status(&args_da_sessao(&dir, "status")).unwrap();
    let pedido = servidor.join().unwrap();
    assert_eq!(pedido.trim_end(), "status");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn status_reprova_sessao_sem_canal_de_controle() {
    let dir = std::env::temp_dir().join(format!("wyd-captura-semcanal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let erro = status(&args_da_sessao(&dir, "status")).unwrap_err();
    assert!(erro.contains("canal de controle"), "erro: {erro}");
    let _ = std::fs::remove_dir_all(&dir);
}
