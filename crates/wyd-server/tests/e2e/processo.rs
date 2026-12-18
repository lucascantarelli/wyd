//! Processo real: sobe, responde `/health`, desce e reinicia no mesmo par de portas.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn porta() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    listener.local_addr().expect("addr").port()
}

fn subir(health: u16, metrics: u16, game: u16) -> Child {
    comando(health, metrics, game).spawn().expect("sobe")
}

fn comando(health: u16, metrics: u16, game: u16) -> Command {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
    comando
        .env("WYD_SERVER_GROUP_ID", "1")
        .env("WYD_SERVER_CHANNEL", "1")
        .env("WYD_SERVER_HEALTH_BIND", format!("127.0.0.1:{health}"))
        .env("WYD_SERVER_METRICS_BIND", format!("127.0.0.1:{metrics}"))
        .env("WYD_SERVER_GAME_BIND", format!("127.0.0.1:{game}"))
        .env("WYD_SERVER_FEATURES", "-login,-delivery,-control")
        .env("WYD_SERVER_CONTROL_TOKEN", "segredo-local")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    comando
}

fn requisitar(porta: u16, metodo: &str, rota: &str, corpo: &str, token: Option<&str>) -> String {
    let Ok(mut conexao) = TcpStream::connect(("127.0.0.1", porta)) else {
        return String::new();
    };
    let auth = token
        .map(|valor| format!("Authorization: Bearer {valor}\r\n"))
        .unwrap_or_default();
    let requisicao = format!(
        "{metodo} {rota} HTTP/1.1\r\nHost: localhost\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = conexao.write_all(requisicao.as_bytes());
    let mut resposta = String::new();
    let _ = conexao.read_to_string(&mut resposta);
    resposta
}

fn saudavel(porta: u16) -> bool {
    let Ok(mut conexao) = TcpStream::connect(("127.0.0.1", porta)) else {
        return false;
    };
    let _ =
        conexao.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    let mut resposta = String::new();
    let _ = conexao.read_to_string(&mut resposta);
    resposta.starts_with("HTTP/1.1 200")
}

fn esperar(porta: u16) {
    for _ in 0..80 {
        if saudavel(porta) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("processo nao respondeu em 127.0.0.1:{porta}");
}

#[test]
fn sobe_desce_e_reinicia_sem_leak_de_porta() {
    let health = porta();
    let metrics = porta();
    let game = porta();
    let mut primeiro = subir(health, metrics, game);
    esperar(health);
    primeiro.kill().expect("kill");
    primeiro.wait().expect("wait");

    let mut segundo = subir(health, metrics, game);
    esperar(health);
    segundo.kill().expect("kill");
    segundo.wait().expect("wait");
}

#[test]
fn ready_sobe_quando_listeners_habilitados_estao_abertos() {
    let health = porta();
    let metrics = porta();
    let game = porta();
    let mut filho = comando(health, metrics, game).spawn().expect("sobe");
    esperar(health);
    let resposta = requisitar(health, "GET", "/ready", "", None);
    assert!(resposta.starts_with("HTTP/1.1 200 OK"), "{resposta}");
    filho.kill().expect("kill");
    filho.wait().expect("wait");
}

#[test]
fn ready_reprova_quando_listener_habilitado_falha_ao_subir() {
    let ocupado = TcpListener::bind("127.0.0.1:0").expect("ocupa porta");
    let game = ocupado.local_addr().expect("endereco").port();
    let health = porta();
    let metrics = porta();
    let mut filho = comando(health, metrics, game).spawn().expect("sobe");
    esperar(health);
    let resposta = requisitar(health, "GET", "/ready", "", None);
    assert!(resposta.starts_with("HTTP/1.1 503"), "{resposta}");
    filho.kill().expect("kill");
    filho.wait().expect("wait");
    drop(ocupado);
}

#[test]
fn processo_anuncia_tick_do_core_no_inicio() {
    let health = porta();
    let metrics = porta();
    let game = porta();
    let mut filho = comando(health, metrics, game)
        .env("WYD_SERVER_FEATURES", "-login,-delivery,-control")
        .stdout(Stdio::piped())
        .spawn()
        .expect("sobe");
    let stdout = filho.stdout.take().expect("stdout");
    let (tx, rx) = mpsc::channel::<String>();
    let leitor = std::thread::spawn(move || {
        for linha in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(linha).is_err() {
                break;
            }
        }
    });
    let inicio = rx
        .recv_timeout(Duration::from_secs(20))
        .expect("processo não anunciou event=start em 20 s");
    let linha = if inicio.contains("event=start") {
        inicio
    } else {
        loop {
            match rx.recv_timeout(Duration::from_secs(20)) {
                Ok(linha) if linha.contains("event=start") => break linha,
                Ok(_) => continue,
                Err(_) => panic!("processo não anunciou event=start em 20 s"),
            }
        }
    };
    assert!(linha.contains("channel=1 "), "{linha}");
    assert!(
        linha.contains("core_tick=1"),
        "core não ligado no processo: {linha}"
    );
    filho.kill().expect("kill");
    filho.wait().expect("wait");
    let _ = leitor.join();
}

#[test]
fn ready_reprova_503_com_banco_configurado_inacessivel_sem_sleep() {
    let health = porta();
    let metrics = porta();
    let game = porta();
    let mut filho = comando(health, metrics, game)
        .env(
            "WYD_DB_URL_GAME",
            "postgres://wyd_game:test@127.0.0.1:1/wyd",
        )
        .stdout(Stdio::piped())
        .spawn()
        .expect("sobe");
    let stdout = filho.stdout.take().expect("stdout");
    let (tx, rx) = mpsc::channel::<String>();
    let leitor = std::thread::spawn(move || {
        for linha in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(linha).is_err() {
                break;
            }
        }
    });
    let prazo = Instant::now() + Duration::from_secs(20);
    loop {
        let restante = prazo
            .checked_duration_since(Instant::now())
            .expect("processo não anunciou event=start em 20 s");
        match rx.recv_timeout(restante) {
            Ok(linha) if linha.contains("event=start") => {
                assert!(linha.contains("bind="), "{linha}");
                break;
            }
            Ok(_) => continue,
            Err(_) => panic!("processo não anunciou event=start em 20 s"),
        }
    }
    let resposta = loop {
        let resposta = requisitar(health, "GET", "/ready", "", None);
        if !resposta.is_empty() {
            break resposta;
        }
        assert!(Instant::now() < prazo, "processo não abriu /ready em 20 s");
        std::thread::yield_now();
    };
    assert!(resposta.starts_with("HTTP/1.1 503"), "{resposta}");
    assert!(resposta.ends_with("{\"pronto\":false}"), "{resposta}");
    filho.kill().expect("kill");
    filho.wait().expect("wait");
    let _ = leitor.join();
}

#[test]
fn control_desligado_recusa_mesmo_com_token() {
    let health = porta();
    let metrics = porta();
    let game = porta();
    let mut filho = comando(health, metrics, game)
        .env(
            "WYD_SERVER_FEATURES",
            "-login,-game,-metrics,-delivery,-control",
        )
        .spawn()
        .expect("sobe");
    esperar(health);
    let resposta = requisitar(
        health,
        "GET",
        "/internal/v1/control",
        "",
        Some("segredo-local"),
    );
    assert!(resposta.starts_with("HTTP/1.1 404"), "{resposta}");
    filho.kill().expect("kill");
    filho.wait().expect("wait");
}

#[test]
fn control_ligado_falha_fechado_sem_material_tls() {
    let health = porta();
    let metrics = porta();
    let game = porta();
    let saida = comando(health, metrics, game)
        .env("WYD_SERVER_FEATURES", "-login,-delivery")
        .env_remove("WYD_SERVER_CONTROL_TLS_CERT")
        .env_remove("WYD_SERVER_CONTROL_TLS_KEY")
        .env_remove("WYD_SERVER_CONTROL_TLS_CA")
        .stderr(Stdio::piped())
        .output()
        .expect("roda o wyd-server");
    assert!(!saida.status.success(), "processo deveria falhar fechado");
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(
        stderr.contains("motivo=controle_tls_config"),
        "stderr sem erro de configuracao TLS: {stderr}"
    );
}
