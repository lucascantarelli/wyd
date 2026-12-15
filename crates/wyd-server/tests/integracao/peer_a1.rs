//! Integração PEER-A1: o ECAP conecta no peer local e a captura fecha completa.
//!
//! O cliente é sintético: envia um frame de 20 bytes (12 de `HEADER` + 8 de corpo) e recebe o
//! `HEADER` de 12 bytes do peer. É o caminho do fio, não o cliente 7662 — a captura real continua
//! dependendo do operador e da segunda leitura (`LCLI-03`/`LPRT-10`).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use wyd_server::adaptador::captura::ecap::{capturar, verificar, Comando, Config, Evento, Resumo};
use wyd_server::adaptador::captura::peer::{servir, Pronto};

fn raiz_temp(nome: &str) -> PathBuf {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("peer-a1-{nome}-{n}"))
}

/// Frame mínimo do cliente: `Size=20`, `KeyWord=7`, `Type=2`, `ID=0x0102` e 8 bytes de corpo.
fn frame_do_cliente() -> [u8; 20] {
    let mut f = [0u8; 20];
    f[0..2].copy_from_slice(&20u16.to_le_bytes());
    f[2] = 7;
    f[4..6].copy_from_slice(&2u16.to_le_bytes());
    f[6..8].copy_from_slice(&0x0102u16.to_le_bytes());
    f[12..].copy_from_slice(b"handshak");
    f
}

#[test]
fn ecap_com_peer_a1_fecha_captura_completa() {
    let (tx_peer, rx_peer) = mpsc::channel::<Pronto>();
    // Ociosidade padrão (120 s): o peer só pode sair porque o ECAP fecha o socket, não por timeout.
    let peer = std::thread::spawn(move || servir("127.0.0.1:0", tx_peer));
    let peer_addr = rx_peer
        .recv_timeout(Duration::from_secs(5))
        .expect("peer não publicou a porta efêmera")
        .listen;
    assert!(peer_addr.starts_with("127.0.0.1:"), "{peer_addr}");

    let raiz = raiz_temp("completa");
    let cfg = configurar(&raiz, &peer_addr);
    let (tx_ctrl, rx_ctrl) = mpsc::channel();
    let (tx_ev, rx_ev) = mpsc::channel();
    let sessao = std::thread::spawn(move || capturar(cfg, rx_ctrl, tx_ev));

    let listen = esperar_listen(&rx_ev);
    let cliente = abrir_frame(&listen);

    tx_ctrl.send(Comando::Mark("handshake_end".into())).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    drop(cliente);

    let (tx_ack, rx_ack) = mpsc::channel();
    let antes_do_stop = std::time::Instant::now();
    tx_ctrl.send(Comando::Stop { responder: tx_ack }).unwrap();
    let resumo = sessao.join().unwrap().unwrap();
    let ack = rx_ack.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(ack, resumo);

    assert!(
        resumo.completo,
        "motivo={} marcas={:?}",
        resumo.motivo, resumo.marcas
    );
    assert_eq!(resumo.bytes_c2s, 20);
    assert_eq!(resumo.bytes_s2c, 12);
    conferir_marcas(&resumo);

    // O `capture verify` que a CLI chama lê o mesmo arquivo e concorda com o ack.
    let caminho = raiz.join("s1").join("capture.wydcap");
    let do_disco = verificar(&caminho).unwrap();
    assert_eq!(do_disco, resumo);
    assert_eq!(do_disco.bytes_c2s, 20);

    // O `join` do peer não pode ser a prova: se ele ficar preso, o teste esperaria 120 s. Espera
    // curta com `is_finished` e só então colhe o resultado.
    let limite = std::time::Instant::now() + Duration::from_secs(5);
    while !peer.is_finished() && std::time::Instant::now() < limite {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        peer.is_finished(),
        "o peer continuou vivo depois de o ECAP fechar o socket"
    );
    let do_peer = peer.join().unwrap().unwrap();
    assert_eq!(do_peer.c2s, 20, "o peer recebeu o frame inteiro");
    assert_eq!(do_peer.s2c, 12, "o peer respondeu um HEADER");
    assert_eq!(do_peer.frames, 1);
    assert!(
        antes_do_stop.elapsed() < Duration::from_secs(5),
        "o peer só saiu pela ociosidade (120 s), não pelo fechamento do ECAP: {:?}",
        antes_do_stop.elapsed()
    );

    let _ = std::fs::remove_dir_all(&raiz);
}

/// `Config` da sessão de captura, com o peer já publicado.
fn configurar(raiz: &Path, peer: &str) -> Config {
    Config {
        capture_root: raiz.to_path_buf(),
        peer: peer.to_string(),
        scenario: "A1".into(),
        session_id: "s1".into(),
        client_path: "C:\\WYD.exe".into(),
        client_sha256: "abc".into(),
        client_size: 1,
        operator: "op".into(),
        control: String::new(),
        listen: "127.0.0.1:0".into(),
    }
}

/// Espera o evento `Ready` e devolve o endereço de captura.
fn esperar_listen(rx_ev: &mpsc::Receiver<Evento>) -> String {
    loop {
        match rx_ev.recv_timeout(Duration::from_secs(5)).unwrap() {
            Evento::Ready { listen, .. } => break listen,
            _ => continue,
        }
    }
}

/// Conecta o cliente sintético, manda o frame e confere o `HEADER` de resposta.
fn abrir_frame(listen: &str) -> TcpStream {
    let frame = frame_do_cliente();
    let mut cliente = TcpStream::connect(listen).unwrap();
    cliente.write_all(&frame).unwrap();
    cliente.flush().unwrap();

    let mut resposta = [0u8; 12];
    cliente.read_exact(&mut resposta).unwrap();
    assert_eq!(
        u16::from_le_bytes([resposta[0], resposta[1]]),
        12,
        "o peer responde um HEADER puro"
    );
    assert_eq!(resposta[2], 7, "KeyWord ecoado do cliente");
    assert_eq!(
        u16::from_le_bytes([resposta[6], resposta[7]]),
        0x0102,
        "ID ecoado do cliente"
    );
    assert_eq!(resposta[3], 0, "CheckSum é H e não se inventa");
    cliente
}

/// As quatro marcas do fluxo precisam estar no resumo.
fn conferir_marcas(resumo: &Resumo) {
    for marca in [
        "capture_start",
        "client_connected",
        "handshake_end",
        "capture_stop",
    ] {
        assert!(
            resumo.marcas.iter().any(|m| m == marca),
            "faltou {marca}: {:?}",
            resumo.marcas
        );
    }
}
