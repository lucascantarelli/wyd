//! Processo real: sobe, responde `/health`, desce e reinicia no mesmo par de portas.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn porta() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    listener.local_addr().expect("addr").port()
}

fn subir(health: u16, metrics: u16, game: u16) -> Child {
    Command::new(env!("CARGO_BIN_EXE_wyd-server"))
        .env("WYD_SERVER_GROUP_ID", "1")
        .env("WYD_SERVER_CHANNEL", "1")
        .env("WYD_SERVER_HEALTH_BIND", format!("127.0.0.1:{health}"))
        .env("WYD_SERVER_METRICS_BIND", format!("127.0.0.1:{metrics}"))
        .env("WYD_SERVER_GAME_BIND", format!("127.0.0.1:{game}"))
        .env("WYD_SERVER_CONTROL_TOKEN", "segredo-local")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("sobe")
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
