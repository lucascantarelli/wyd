//! Processo real: sobe com binds `:0`, responde `/health`, desce e reinicia nas mesmas portas
//! efetivamente vinculadas.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use super::login_comum::{campo_da_linha, ProcessoFilho, ARRANQUE};

const BIND_EFEMERO: &str = "127.0.0.1:0";

struct Inicio {
    linha: String,
    health: String,
    metrics: String,
    game: String,
}

fn comando(health: &str, metrics: &str, game: &str) -> Command {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
    comando
        .env("WYD_SERVER_GROUP_ID", "1")
        .env("WYD_SERVER_CHANNEL", "1")
        .env("WYD_SERVER_HEALTH_BIND", health)
        .env("WYD_SERVER_METRICS_BIND", metrics)
        .env("WYD_SERVER_GAME_BIND", game)
        .env("WYD_SERVER_FEATURES", "-login,-delivery,-control")
        .env("WYD_SERVER_CONTROL_TOKEN", "segredo-local")
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    comando
}

fn subir(comando: Command) -> (ProcessoFilho, Inicio) {
    let _guard = ARRANQUE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    subir_sem_trava(comando)
}

fn subir_sem_trava(mut comando: Command) -> (ProcessoFilho, Inicio) {
    let mut filho = ProcessoFilho::novo(comando.spawn().expect("sobe"));
    let stdout = filho.crianca().stdout.take().expect("stdout");
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        for linha in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = tx.send(linha);
        }
    });
    let prazo = Instant::now() + Duration::from_secs(20);
    loop {
        let restante = prazo
            .checked_duration_since(Instant::now())
            .expect("processo não anunciou event=start em 20 s");
        match rx.recv_timeout(restante) {
            Ok(linha) if linha.contains("event=start") => {
                let inicio = Inicio {
                    health: campo_da_linha(&linha, "bind="),
                    metrics: campo_da_linha(&linha, "metrics="),
                    game: campo_da_linha(&linha, "game="),
                    linha,
                };
                return (filho, inicio);
            }
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => {
                panic!("processo não anunciou event=start em 20 s")
            }
            Err(RecvTimeoutError::Disconnected) => {
                panic!("processo encerrou antes de event=start")
            }
        }
    }
}

fn requisitar(
    endereco: &str,
    metodo: &str,
    rota: &str,
    corpo: &str,
    token: Option<&str>,
) -> String {
    let Ok(mut conexao) = TcpStream::connect(endereco) else {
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

fn saudavel(endereco: &str) -> bool {
    let Ok(mut conexao) = TcpStream::connect(endereco) else {
        return false;
    };
    let _ =
        conexao.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    let mut resposta = String::new();
    let _ = conexao.read_to_string(&mut resposta);
    resposta.starts_with("HTTP/1.1 200")
}

fn esperar(endereco: &str) {
    for _ in 0..80 {
        if saudavel(endereco) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("processo nao respondeu em {endereco}");
}

#[test]
fn sobe_desce_e_reinicia_sem_leak_de_porta() {
    let _guard = ARRANQUE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (mut primeiro, inicio) = subir_sem_trava(comando(BIND_EFEMERO, BIND_EFEMERO, BIND_EFEMERO));
    esperar(&inicio.health);
    primeiro.encerrar();

    let (mut segundo, segundo_inicio) =
        subir_sem_trava(comando(&inicio.health, &inicio.metrics, &inicio.game));
    assert_eq!(segundo_inicio.health, inicio.health);
    assert_eq!(segundo_inicio.metrics, inicio.metrics);
    assert_eq!(segundo_inicio.game, inicio.game);
    esperar(&segundo_inicio.health);
    segundo.encerrar();
}

#[test]
fn ready_sobe_quando_listeners_habilitados_estao_abertos() {
    let (mut filho, inicio) = subir(comando(BIND_EFEMERO, BIND_EFEMERO, BIND_EFEMERO));
    esperar(&inicio.health);
    let resposta = requisitar(&inicio.health, "GET", "/ready", "", None);
    assert!(resposta.starts_with("HTTP/1.1 200 OK"), "{resposta}");
    filho.encerrar();
}

#[test]
fn ready_reprova_quando_listener_habilitado_falha_ao_subir() {
    let (ocupado, mut filho, inicio) = {
        let _guard = ARRANQUE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let ocupado = TcpListener::bind("127.0.0.1:0").expect("ocupa porta");
        let game = ocupado.local_addr().expect("endereco").to_string();
        let (filho, inicio) = subir_sem_trava(comando(BIND_EFEMERO, BIND_EFEMERO, &game));
        (ocupado, filho, inicio)
    };
    esperar(&inicio.health);
    let resposta = requisitar(&inicio.health, "GET", "/ready", "", None);
    assert!(resposta.starts_with("HTTP/1.1 503"), "{resposta}");
    filho.encerrar();
    drop(ocupado);
}

#[test]
fn processo_anuncia_tick_do_core_no_inicio() {
    let (mut filho, inicio) = subir(comando(BIND_EFEMERO, BIND_EFEMERO, BIND_EFEMERO));
    assert!(inicio.linha.contains("channel=1 "), "{}", inicio.linha);
    assert!(
        inicio.linha.contains("core_tick=1"),
        "core não ligado no processo: {}",
        inicio.linha
    );
    filho.encerrar();
}

#[test]
fn boot_falha_fechado_com_banco_configurado_inacessivel_sem_sleep() {
    let saida = comando(BIND_EFEMERO, BIND_EFEMERO, BIND_EFEMERO)
        .env(
            "WYD_DB_URL_GAME",
            "postgres://wyd_game:test@127.0.0.1:1/wyd",
        )
        .stderr(Stdio::piped())
        .output()
        .expect("roda o wyd-server");
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(!saida.status.success(), "boot fail-closed deve falhar");
    assert!(
        stderr.contains("event=fatal motivo=persistencia_canal erro=conteúdo de NPCs"),
        "stderr sem o fatal esperado: {stderr}"
    );
    let stdout = String::from_utf8_lossy(&saida.stdout);
    assert!(
        !stdout.contains("event=start"),
        "boot fail-closed não pode anunciar início: {stdout}"
    );
}

#[test]
fn control_desligado_recusa_mesmo_com_token() {
    let mut cmd = comando(BIND_EFEMERO, BIND_EFEMERO, BIND_EFEMERO);
    cmd.env(
        "WYD_SERVER_FEATURES",
        "-login,-game,-metrics,-delivery,-control",
    );
    let (mut filho, inicio) = subir(cmd);
    esperar(&inicio.health);
    let resposta = requisitar(
        &inicio.health,
        "GET",
        "/internal/v1/control",
        "",
        Some("segredo-local"),
    );
    assert!(resposta.starts_with("HTTP/1.1 404"), "{resposta}");
    filho.encerrar();
}

#[test]
fn control_ligado_falha_fechado_sem_material_tls() {
    let saida = comando(BIND_EFEMERO, BIND_EFEMERO, BIND_EFEMERO)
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
