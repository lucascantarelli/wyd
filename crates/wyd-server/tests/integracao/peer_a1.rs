//! Integração PEER-A1: o ECAP conecta no peer local e a captura fecha completa.
//!
//! O cliente é sintético: envia um frame de 20 bytes (12 de `HEADER` + 8 de corpo) e recebe o
//! `HEADER` de 12 bytes do peer. É o caminho do fio, não o cliente 7662 — a captura real continua
//! dependendo do operador e da segunda leitura (`LCLI-03`/`LPRT-10`).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use wyd_server::adaptador::captura::ecap::{capturar, verificar, Comando, Config, Evento, Resumo};
use wyd_server::adaptador::captura::peer::{
    responder, servir, servir_com_ociosidade, validar_listen, Pronto, ResumoPeer, HEADER_SIZE,
    PROCEDENCIA,
};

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

#[test]
fn listen_recusa_fora_de_loopback() {
    assert!(validar_listen("127.0.0.1:0").is_ok());
    assert!(validar_listen("0.0.0.0:9000").is_err());
    assert!(validar_listen("[::]:9000").is_err());
    assert!(validar_listen("localhost:9000").is_err());
    assert!(validar_listen("256.0.0.1:1").is_err());
}

#[test]
fn peer_sem_conexao_encerra_na_ociosidade() {
    let (tx, rx) = mpsc::channel();
    let inicio = Instant::now();
    let resumo = servir_com_ociosidade("127.0.0.1:0", tx, Duration::from_millis(200))
        .expect("peer sem conexão não deve falhar");
    assert!(rx.recv_timeout(Duration::from_secs(1)).is_ok());
    assert_eq!(resumo, ResumoPeer::default());
    assert!(inicio.elapsed() < Duration::from_secs(3));
}

#[test]
fn resposta_e_header_puro_com_keyword_e_id_do_cliente() {
    let mut pedido = [0u8; HEADER_SIZE];
    pedido[0..2].copy_from_slice(&20u16.to_le_bytes());
    pedido[2] = 7;
    pedido[3] = 0xff;
    pedido[4..6].copy_from_slice(&0x0002u16.to_le_bytes());
    pedido[6..8].copy_from_slice(&0x0102u16.to_le_bytes());
    let r = responder(&pedido);
    assert_eq!(u16::from_le_bytes([r[0], r[1]]), HEADER_SIZE as u16);
    assert_eq!(r[2], 7);
    assert_eq!(r[3], 0, "checksum é H e não se inventa");
    assert_eq!(u16::from_le_bytes([r[4], r[5]]), 0);
    assert_eq!(u16::from_le_bytes([r[6], r[7]]), 0x0102);
    assert_eq!(PROCEDENCIA, "H");
}

/// Cliente que conecta e não envia nada encerra pelo timeout sem virar erro.
#[test]
fn cliente_ocioso_encerra_o_peer_sem_erro() {
    let (tx, rx) = mpsc::channel();
    let peer = std::thread::spawn(move || {
        servir_com_ociosidade("127.0.0.1:0", tx, Duration::from_millis(200))
    });
    let pronto = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let _cliente = TcpStream::connect(&pronto.listen).unwrap();
    let resumo = peer
        .join()
        .unwrap()
        .expect("timeout de leitura do primeiro frame não é erro de I/O");
    assert_eq!(resumo, ResumoPeer::default());
}

/// Enviar o primeiro frame em conta-gotas não pode estender o prazo total do handshake.
#[test]
fn primeiro_frame_em_conta_gotas_respeita_o_prazo_total() {
    let (tx, rx) = mpsc::channel();
    let peer = std::thread::spawn(move || {
        servir_com_ociosidade("127.0.0.1:0", tx, Duration::from_millis(200))
    });
    let pronto = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let mut cliente = TcpStream::connect(&pronto.listen).unwrap();
    let inicio = Instant::now();
    let escritor = std::thread::spawn(move || {
        let mut frame = [0u8; 20];
        frame[0] = 20;
        for byte in frame {
            if cliente.write_all(&[byte]).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
    });
    let resumo = peer.join().unwrap().expect("peer deve encerrar pelo prazo");
    let decorrido = inicio.elapsed();
    let _ = escritor.join();
    assert_eq!(
        resumo.s2c, 0,
        "peer não pode responder depois do prazo total: {resumo:?}"
    );
    assert_eq!(resumo.frames, 0, "não houve primeiro frame completo");
    assert!(
        decorrido < Duration::from_millis(650),
        "o prazo total do handshake foi estendido pelo conta-gotas: {decorrido:?}"
    );
}
