//! Integração do ECAP: loopback-only, recusa de raiz no repositório e captura bidirecional.

use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use wyd_server::adaptador::captura::ecap::{
    capturar, dentro_de_repositorio, validar_peer, verificar, Comando, Config, Estado, Evento,
    Resumo,
};

/// Cabeçalho JSON gravado logo depois do magic, da versão e do tamanho.
fn cabecalho_do_arquivo(caminho: &Path) -> String {
    let bytes = std::fs::read(caminho).unwrap();
    assert_eq!(&bytes[0..8], b"WYDCAP01");
    let tam = u16::from_le_bytes([bytes[10], bytes[11]]) as usize;
    String::from_utf8_lossy(&bytes[12..12 + tam]).to_string()
}

/// `AAAA-MM-DDTHH:MM:SSZ`, sem `unix:` e com campos em faixa.
fn assert_utc_iso8601(valor: &str) {
    let b = valor.as_bytes();
    assert_eq!(b.len(), 20, "timestamp: {valor}");
    assert!(!valor.starts_with("unix:"), "timestamp: {valor}");
    for (i, c) in b.iter().enumerate() {
        match i {
            4 | 7 => assert_eq!(*c, b'-', "timestamp: {valor}"),
            10 => assert_eq!(*c, b'T', "timestamp: {valor}"),
            13 | 16 => assert_eq!(*c, b':', "timestamp: {valor}"),
            19 => assert_eq!(*c, b'Z', "timestamp: {valor}"),
            _ => assert!(c.is_ascii_digit(), "timestamp: {valor}"),
        }
    }
    let numero = |de: usize, ate: usize| valor[de..ate].parse::<u32>().unwrap();
    let (mes, dia) = (numero(5, 7), numero(8, 10));
    let (hora, minuto, segundo) = (numero(11, 13), numero(14, 16), numero(17, 19));
    assert!((1..=12).contains(&mes), "timestamp: {valor}");
    assert!((1..=31).contains(&dia), "timestamp: {valor}");
    assert!(
        hora < 24 && minuto < 60 && segundo < 60,
        "timestamp: {valor}"
    );
    assert!(numero(0, 4) >= 2020, "timestamp: {valor}");
}

fn raiz_temp(nome: &str) -> PathBuf {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("ecap-{nome}-{n}"))
}

struct ProcessoEcap(Option<std::process::Child>);

impl ProcessoEcap {
    fn novo(filho: std::process::Child) -> Self {
        Self(Some(filho))
    }

    fn crianca(&mut self) -> &mut std::process::Child {
        self.0.as_mut().expect("processo já encerrado")
    }

    fn encerrar(&mut self) {
        if let Some(mut filho) = self.0.take() {
            let _ = filho.kill();
            let _ = filho.wait();
        }
    }

    fn esperar(&mut self) -> std::io::Result<std::process::ExitStatus> {
        let mut filho = self.0.take().expect("processo já encerrado");
        let status = filho.wait();
        if status.is_err() {
            let _ = filho.kill();
            let _ = filho.wait();
        }
        status
    }
}

impl Drop for ProcessoEcap {
    fn drop(&mut self) {
        self.encerrar();
    }
}

#[test]
fn peer_fora_de_loopback_e_recusado() {
    assert!(validar_peer("10.0.0.1:8281").is_err());
    assert!(validar_peer("example.com:8281").is_err());
    assert!(validar_peer("127.0.0.1:8281").is_ok());
}

#[test]
fn listen_fora_de_loopback_e_recusado() {
    use wyd_server::adaptador::captura::ecap::validar_listen;

    assert!(validar_listen("0.0.0.0:8281").is_err());
    assert!(validar_listen("[::]:8281").is_err());
    assert!(validar_listen("localhost:8281").is_err());
    assert_eq!(validar_listen("127.0.0.1:8281").unwrap().port(), 8281);
    assert_eq!(
        validar_listen("127.0.0.2:8281").unwrap().ip().to_string(),
        "127.0.0.2"
    );
}

#[test]
fn escuta_na_porta_fixa_publicada_no_ready() {
    // Porta fixa fora da faixa efêmera: reservar uma porta `:0`, soltar e pedir ao ECAP para
    // reabrir abria uma corrida com os outros testes (e com o próprio SO) entre o release e o
    // bind. A porta 18081 não é usada por nenhum outro teste e não dispara o `serv00` da 8281.
    const PORTA: u16 = 18_081;
    let porta = PORTA;

    let raiz = raiz_temp("porta-fixa");
    let mut cfg = config_escuta(&raiz);
    cfg.listen = format!("127.0.0.1:{porta}");
    let (tx_ctrl, rx_ctrl) = mpsc::channel();
    let (tx_ev, rx_ev) = mpsc::channel();
    let sessao = std::thread::spawn(move || capturar(cfg, rx_ctrl, tx_ev));

    let listen = loop {
        match rx_ev.recv_timeout(Duration::from_secs(5)).unwrap() {
            Evento::Ready { listen, .. } => break listen,
            _ => continue,
        }
    };
    assert_eq!(listen, format!("127.0.0.1:{porta}"));

    let ack = parar(&tx_ctrl);
    sessao.join().unwrap().unwrap();
    let _ = ack.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&raiz);
}

struct SessaoViva {
    listen: String,
    tx_ctrl: mpsc::Sender<Comando>,
    rx_ev: mpsc::Receiver<Evento>,
    join: std::thread::JoinHandle<Result<Resumo, wyd_server::adaptador::captura::ecap::Erro>>,
    raiz: PathBuf,
}

fn subir_sessao(ip: [u8; 4], nome: &str, peer_addr: SocketAddr) -> SessaoViva {
    let raiz = raiz_temp(nome);
    let mut cfg = config_escuta(&raiz);
    cfg.peer = peer_addr.to_string();
    cfg.listen = format!("{}.{}.{}.{}:0", ip[0], ip[1], ip[2], ip[3]);
    let (tx_ctrl, rx_ctrl) = mpsc::channel();
    let (tx_ev, rx_ev) = mpsc::channel();
    let join = std::thread::spawn(move || capturar(cfg, rx_ctrl, tx_ev));
    let listen = loop {
        match rx_ev.recv_timeout(Duration::from_secs(5)).unwrap() {
            Evento::Ready { listen, .. } => break listen,
            _ => continue,
        }
    };
    SessaoViva {
        listen,
        tx_ctrl,
        rx_ev,
        join,
        raiz,
    }
}

fn peer_eco(ip: [u8; 4]) -> SocketAddr {
    let peer = TcpListener::bind((IpAddr::from(ip), 0)).unwrap();
    let addr = peer.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = peer.accept() {
            let mut buf = [0u8; 16];
            if let Ok(n) = s.read(&mut buf) {
                let _ = s.write_all(&buf[..n]);
                let _ = s.flush();
            }
            std::thread::sleep(Duration::from_millis(600));
        }
    });
    addr
}

#[test]
fn duas_sessoes_em_loopbacks_distintos_coexistem() {
    let peer_a = peer_eco([127, 0, 0, 1]);
    let peer_b = peer_eco([127, 0, 0, 2]);
    let a = subir_sessao([127, 0, 0, 1], "dois-a", peer_a);
    let b = subir_sessao([127, 0, 0, 2], "dois-b", peer_b);
    assert!(a.listen.starts_with("127.0.0.1:"), "listen={}", a.listen);
    assert!(b.listen.starts_with("127.0.0.2:"), "listen={}", b.listen);

    for (sessao, carga) in [(&a, b"um01".as_slice()), (&b, b"dois".as_slice())] {
        let mut cliente = TcpStream::connect(&sessao.listen).unwrap();
        cliente.write_all(carga).unwrap();
        cliente.flush().unwrap();
        let mut eco = vec![0u8; carga.len()];
        cliente.read_exact(&mut eco).unwrap();
        assert_eq!(eco, carga);
        esperar_bytes_gravados(&sessao.tx_ctrl, carga.len() as u64);
        sessao
            .tx_ctrl
            .send(Comando::Mark("handshake_end".into()))
            .unwrap();
    }

    let ack_a = parar(&a.tx_ctrl);
    let ack_b = parar(&b.tx_ctrl);
    let resumo_a = a.join.join().unwrap().unwrap();
    let resumo_b = b.join.join().unwrap().unwrap();
    assert_eq!(
        ack_a.recv_timeout(Duration::from_secs(5)).unwrap(),
        resumo_a
    );
    assert_eq!(
        ack_b.recv_timeout(Duration::from_secs(5)).unwrap(),
        resumo_b
    );
    for (rotulo, resumo) in [("a", &resumo_a), ("b", &resumo_b)] {
        assert!(resumo.completo, "sessao={rotulo} motivo={}", resumo.motivo);
        assert!(resumo.bytes_c2s > 0, "sessao={rotulo}");
        assert!(resumo.bytes_s2c > 0, "sessao={rotulo}");
    }
    drop(a.rx_ev);
    drop(b.rx_ev);
    let _ = std::fs::remove_dir_all(&a.raiz);
    let _ = std::fs::remove_dir_all(&b.raiz);
}

#[test]
fn raiz_dentro_do_repositorio_e_detectada() {
    // A raiz do worktree tem `.git`.
    assert!(dentro_de_repositorio(Path::new(".")));
    assert!(!dentro_de_repositorio(&raiz_temp("fora")));
}

#[test]
fn captura_bidirecional_grava_arquivo_completo() {
    // Peer loopback que responde o que recebe.
    let peer = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).unwrap();
    let peer_addr = peer.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = peer.accept() {
            let mut buf = [0u8; 16];
            if let Ok(n) = s.read(&mut buf) {
                let _ = s.write_all(&buf[..n]);
                let _ = s.flush();
            }
            std::thread::sleep(Duration::from_millis(600));
        }
    });

    let raiz = raiz_temp("sessao");
    let cfg = Config {
        capture_root: raiz.clone(),
        peer: peer_addr.to_string(),
        scenario: "A1".into(),
        session_id: "s1".into(),
        client_path: "C:\\WYD.exe".into(),
        client_sha256: "abc".into(),
        client_size: 1,
        operator: "op".into(),
        control: String::new(),
        listen: "127.0.0.1:0".into(),
    };
    let (tx_ctrl, rx_ctrl) = mpsc::channel();
    let (tx_ev, rx_ev) = mpsc::channel();

    let sessao = std::thread::spawn(move || capturar(cfg, rx_ctrl, tx_ev));

    let listen = loop {
        match rx_ev.recv_timeout(Duration::from_secs(5)).unwrap() {
            Evento::Ready { listen, .. } => break listen,
            _ => continue,
        }
    };

    let mut cliente = TcpStream::connect(&listen).unwrap();
    cliente.write_all(b"ping").unwrap();
    cliente.flush().unwrap();
    let mut eco = [0u8; 4];
    cliente.read_exact(&mut eco).unwrap();
    assert_eq!(&eco, b"ping");

    esperar_bytes_gravados(&tx_ctrl, 4);
    tx_ctrl.send(Comando::Mark("handshake_end".into())).unwrap();
    let ack = parar(&tx_ctrl);

    let resumo = sessao.join().unwrap().unwrap();
    let ack = ack.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(ack, resumo);
    assert!(
        resumo.completo,
        "motivo={} marcas={:?}",
        resumo.motivo, resumo.marcas
    );

    // O cabeçalho gravado tem data ISO-8601, não `unix:<segundos>Z`.
    let cabecalho = cabecalho_do_arquivo(&raiz.join("s1").join("capture.wydcap"));
    assert!(cabecalho.contains("\"session_id\":\"s1\""), "{cabecalho}");
    assert_utc_iso8601(&valor_json(&cabecalho, "started_at_utc"));
    assert!(resumo.bytes_c2s >= 4);
    assert!(resumo.bytes_s2c >= 4);
    assert!(resumo.marcas.iter().any(|m| m == "capture_start"));
    assert!(resumo.marcas.iter().any(|m| m == "handshake_end"));
    assert!(resumo.marcas.iter().any(|m| m == "capture_stop"));
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn raiz_no_repositorio_falha_antes_de_escutar() {
    let cfg = Config {
        capture_root: PathBuf::from("."),
        peer: "127.0.0.1:9".into(),
        scenario: "A1".into(),
        session_id: "s".into(),
        client_path: String::new(),
        client_sha256: String::new(),
        client_size: 0,
        operator: String::new(),
        control: String::new(),
        listen: "127.0.0.1:0".into(),
    };
    let (_tx, rx) = mpsc::channel();
    let (tx_ev, _rx_ev) = mpsc::channel();
    let erro = capturar(cfg, rx, tx_ev).unwrap_err();
    assert!(format!("{erro}").contains("E_CONFIG"));
}

#[test]
fn status_relata_contagens_que_batem_com_o_arquivo() {
    let peer = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).unwrap();
    let peer_addr = peer.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = peer.accept() {
            let mut buf = [0u8; 16];
            if let Ok(n) = s.read(&mut buf) {
                let _ = s.write_all(&buf[..n]);
                let _ = s.flush();
            }
            std::thread::sleep(Duration::from_millis(600));
        }
    });

    let raiz = raiz_temp("status");
    let cfg = Config {
        capture_root: raiz.clone(),
        peer: peer_addr.to_string(),
        scenario: "A1".into(),
        session_id: "s1".into(),
        client_path: "C:\\WYD.exe".into(),
        client_sha256: "abc".into(),
        client_size: 1,
        operator: "op".into(),
        control: String::new(),
        listen: "127.0.0.1:0".into(),
    };
    let (tx_ctrl, rx_ctrl) = mpsc::channel();
    let (tx_ev, rx_ev) = mpsc::channel();
    let sessao = std::thread::spawn(move || capturar(cfg, rx_ctrl, tx_ev));

    let listen = loop {
        match rx_ev.recv_timeout(Duration::from_secs(5)).unwrap() {
            Evento::Ready { listen, .. } => break listen,
            _ => continue,
        }
    };

    let mut cliente = TcpStream::connect(&listen).unwrap();
    cliente.write_all(b"ping").unwrap();
    cliente.flush().unwrap();
    let mut eco = [0u8; 4];
    cliente.read_exact(&mut eco).unwrap();
    assert_eq!(&eco, b"ping");

    // O laço principal grava o que o bombeamento entrega; sem tráfego depois, o
    // estado consultado aqui é o que o arquivo final tem de bytes.
    let vivo = esperar_bytes_gravados(&tx_ctrl, 4);

    assert_eq!(vivo.fase, "proxying");
    assert!(vivo.cliente_conectado);
    assert_eq!(vivo.session_id, "s1");
    assert!(vivo.registros >= 4, "registros={}", vivo.registros);
    assert!(vivo.decorrido_ms > 0);
    assert!(vivo.marcas.iter().any(|m| m == "capture_start"));
    assert!(vivo.marcas.iter().any(|m| m == "client_connected"));

    tx_ctrl.send(Comando::Mark("handshake_end".into())).unwrap();
    let ack = parar(&tx_ctrl);
    let resumo = sessao.join().unwrap().unwrap();
    assert_eq!(ack.recv_timeout(Duration::from_secs(5)).unwrap(), resumo);

    // O que `status` relatou é exatamente o que o arquivo gravou.
    assert_eq!(vivo.bytes_c2s, resumo.bytes_c2s);
    assert_eq!(vivo.bytes_s2c, resumo.bytes_s2c);
    assert_eq!(vivo.bytes_c2s, 4);
    assert_eq!(vivo.bytes_s2c, 4);
    assert!(
        resumo.registros > vivo.registros,
        "vivo={} final={}",
        vivo.registros,
        resumo.registros
    );
    assert!(vivo.registros >= vivo.marcas.len() as u64);
    assert!(resumo.marcas.starts_with(&vivo.marcas));

    let do_arquivo = verificar(Path::new(&vivo.capture)).unwrap();
    assert_eq!(do_arquivo.bytes_c2s, vivo.bytes_c2s);
    assert_eq!(do_arquivo.bytes_s2c, vivo.bytes_s2c);
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn stop_na_escuta_encerra_com_motivo_stop() {
    use std::time::Instant;

    // Ninguém conecta: a sessão fica na fase de escuta até o `stop`.
    let peer = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).unwrap();
    let peer_addr = peer.local_addr().unwrap();
    let raiz = raiz_temp("stop-escuta");
    let cfg = Config {
        capture_root: raiz.clone(),
        peer: peer_addr.to_string(),
        scenario: "A1".into(),
        session_id: "s1".into(),
        client_path: String::new(),
        client_sha256: String::new(),
        client_size: 0,
        operator: "op".into(),
        control: String::new(),
        listen: "127.0.0.1:0".into(),
    };
    let (tx_ctrl, rx_ctrl) = mpsc::channel();
    let (tx_ev, rx_ev) = mpsc::channel();
    let sessao = std::thread::spawn(move || capturar(cfg, rx_ctrl, tx_ev));

    loop {
        match rx_ev.recv_timeout(Duration::from_secs(5)).unwrap() {
            Evento::Ready { .. } => break,
            _ => continue,
        }
    }

    let (tx_resp, rx_resp) = mpsc::channel();
    tx_ctrl
        .send(Comando::Status { responder: tx_resp })
        .unwrap();
    let ouvindo = rx_resp.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(ouvindo.fase, "listening");
    assert!(!ouvindo.cliente_conectado);

    let inicio = Instant::now();
    let ack = parar(&tx_ctrl);
    let resumo = sessao.join().unwrap().unwrap();
    let ack = ack.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(ack.motivo, "stop");
    // Sem esperar nada além do ack, o arquivo já tem `END`.
    let na_escuta = verificar(&raiz.join("s1").join("capture.wydcap")).unwrap();
    assert_eq!(na_escuta, ack);

    assert!(
        inicio.elapsed() < Duration::from_secs(10),
        "stop não encerrou na escuta: {:?}",
        inicio.elapsed()
    );
    assert_eq!(resumo.motivo, "stop");
    assert!(!resumo.completo);
    assert_eq!(resumo.bytes_c2s, 0);
    assert_eq!(resumo.bytes_s2c, 0);
    assert!(resumo.marcas.iter().any(|m| m == "capture_start"));
    assert!(resumo.marcas.iter().any(|m| m == "capture_stop"));

    assert_eq!(resumo.registros, ack.registros);
    drop(peer);
    let _ = std::fs::remove_dir_all(&raiz);
}

fn config_escuta(raiz: &Path) -> Config {
    Config {
        capture_root: raiz.to_path_buf(),
        peer: "127.0.0.1:9".into(),
        scenario: "A1".into(),
        session_id: "s1".into(),
        client_path: String::new(),
        client_sha256: String::new(),
        client_size: 0,
        operator: "op".into(),
        control: String::new(),
        listen: "127.0.0.1:0".into(),
    }
}

#[test]
fn segunda_sessao_nao_sobrescreve_a_captura() {
    let raiz = raiz_temp("nao-sobrescreve");

    // Primeira sessão: `stop` na escuta encerra rápido e deixa `capture.wydcap` no disco.
    let (tx_ctrl, rx_ctrl) = mpsc::channel();
    let (tx_ev, rx_ev) = mpsc::channel();
    let raiz_sessao = raiz.clone();
    let sessao = std::thread::spawn(move || capturar(config_escuta(&raiz_sessao), rx_ctrl, tx_ev));
    loop {
        match rx_ev.recv_timeout(Duration::from_secs(5)).unwrap() {
            Evento::Ready { .. } => break,
            _ => continue,
        }
    }
    let ack = parar(&tx_ctrl);
    let primeira = sessao.join().unwrap().unwrap();
    assert_eq!(ack.recv_timeout(Duration::from_secs(5)).unwrap(), primeira);
    assert_eq!(primeira.motivo, "stop");

    let caminho = raiz.join("s1").join("capture.wydcap");
    let antes = std::fs::read(&caminho).unwrap();

    // Segunda sessão no mesmo diretório: falha sem truncar nem reescrever a primeira.
    let (_tx2, rx2) = mpsc::channel();
    let (tx_ev2, _rx_ev2) = mpsc::channel();
    let erro = capturar(config_escuta(&raiz), rx2, tx_ev2).unwrap_err();
    assert!(
        format!("{erro}").contains("já existe"),
        "erro inesperado: {erro}"
    );
    assert_eq!(std::fs::read(&caminho).unwrap(), antes);
    let conferido = verificar(&caminho).unwrap();
    assert_eq!(conferido.motivo, "stop");
    assert_eq!(conferido.registros, primeira.registros);
    let _ = std::fs::remove_dir_all(&raiz);
}

/// Consulta o estado até o laço principal gravar os bytes dos dois sentidos, sem `sleep`.
fn esperar_bytes_gravados(tx: &mpsc::Sender<Comando>, minimo: u64) -> Estado {
    let prazo = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let (tx_resp, rx_resp) = mpsc::channel();
        tx.send(Comando::Status { responder: tx_resp }).unwrap();
        let estado = rx_resp
            .recv_timeout(Duration::from_secs(5))
            .expect("ECAP não respondeu ao status");
        if estado.bytes_c2s >= minimo && estado.bytes_s2c >= minimo {
            return estado;
        }
        assert!(
            std::time::Instant::now() < prazo,
            "bytes não gravados: c2s={} s2c={}",
            estado.bytes_c2s,
            estado.bytes_s2c
        );
        std::thread::yield_now();
    }
}

/// Envia `stop` e devolve o canal do ack, que só chega com a captura finalizada.
fn parar(tx: &mpsc::Sender<Comando>) -> mpsc::Receiver<Resumo> {
    let (tx_ack, rx_ack) = mpsc::channel();
    tx.send(Comando::Stop { responder: tx_ack }).unwrap();
    rx_ack
}

/// Conversa com o canal de controle do endpoint, como a CLI: uma conexão por comando.
fn comando(control: &str, cmd: &str) -> String {
    // No Windows o RST pode chegar entre o `connect` e o `write` quando o endpoint fecha a
    // conexão de controle logo depois do ack; repetir a conexão não esconde falha de protocolo,
    // só absorve essa corrida de fechamento.
    for tentativa in 0..3 {
        let s = TcpStream::connect(control).unwrap();
        let mut escritor = s.try_clone().unwrap();
        let mut leitor = std::io::BufReader::new(s);
        let escrita = escritor
            .write_all(cmd.as_bytes())
            .and_then(|()| escritor.write_all(b"\n"))
            .and_then(|()| escritor.flush());
        if escrita.is_err() && tentativa < 2 {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        escrita.unwrap();
        let mut linha = String::new();
        let _ = std::io::BufRead::read_line(&mut leitor, &mut linha);
        return linha.trim_end().to_string();
    }
    unreachable!("três tentativas de comando")
}

#[test]
fn ack_de_stop_chega_com_o_arquivo_ja_finalizado() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    // Peer loopback que responde o que recebe.
    let peer = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).unwrap();
    let peer_addr = peer.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = peer.accept() {
            let mut buf = [0u8; 16];
            if let Ok(n) = s.read(&mut buf) {
                let _ = s.write_all(&buf[..n]);
                let _ = s.flush();
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    });

    // O peer fica aberto até a sessão terminar; 600 ms era corrida no Windows
    // (o processo podia encerrar entre o `connect` e o `write_all` do comando).
    let raiz = raiz_temp("ack-final");
    let eventos = raiz.join("s").join("events.jsonl");
    let captura = raiz.join("s").join("capture.wydcap");
    let mut filho = ProcessoEcap::novo(
        Command::new(env!("CARGO_BIN_EXE_wyd-capture-endpoint"))
            .arg("--capture-root")
            .arg(&raiz)
            .arg("--peer")
            .arg(peer_addr.to_string())
            .arg("--session-id")
            .arg("s")
            .arg("--control")
            .arg("127.0.0.1:0")
            .arg("--events")
            .arg(&eventos)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );

    let mut leitor = BufReader::new(filho.crianca().stdout.take().unwrap());
    let mut pronto = String::new();
    leitor.read_line(&mut pronto).unwrap();
    let listen = valor_json(&pronto, "listen");
    let control = valor_json(&pronto, "control");

    let mut cliente = TcpStream::connect(&listen).unwrap();
    cliente.write_all(b"ping").unwrap();
    cliente.flush().unwrap();
    let mut eco = [0u8; 4];
    cliente.read_exact(&mut eco).unwrap();
    assert_eq!(&eco, b"ping");

    let _ = comando(&control, "mark handshake_end");
    let ack = comando(&control, "stop");
    assert!(ack.contains("\"ok\""), "ack: {ack}");
    assert!(ack.contains("\"complete\":true"), "ack: {ack}");

    // Nada de espera: o ack só sai depois de `capture_stop` e do `END`, então o arquivo já fecha.
    let resumo = verificar(&captura).expect("END já estava escrito quando o ack chegou");
    assert!(resumo.completo, "{resumo:?}");
    assert_eq!(resumo.motivo, "stop");
    assert!(filho.esperar().unwrap().success());

    let log = std::fs::read_to_string(&eventos).unwrap();
    assert!(log.contains("\"event\":\"closed\""), "{log}");
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn mark_na_escuta_entra_no_arquivo_e_no_ack() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    let raiz = raiz_temp("mark-escuta");
    let eventos = raiz.join("s").join("events.jsonl");
    let captura = raiz.join("s").join("capture.wydcap");
    let mut filho = ProcessoEcap::novo(
        Command::new(env!("CARGO_BIN_EXE_wyd-capture-endpoint"))
            .arg("--capture-root")
            .arg(&raiz)
            .arg("--peer")
            .arg("127.0.0.1:9")
            .arg("--session-id")
            .arg("s")
            .arg("--control")
            .arg("127.0.0.1:0")
            .arg("--events")
            .arg(&eventos)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );

    let mut leitor = BufReader::new(filho.crianca().stdout.take().unwrap());
    let mut pronto = String::new();
    leitor.read_line(&mut pronto).unwrap();
    assert!(pronto.contains("\"ready\""), "primeira linha: {pronto}");
    let control = valor_json(&pronto, "control");

    // Sem cliente, na fase de escuta: a marca tem de ir para o arquivo e o ack é `ok`.
    let ack = comando(&control, "mark phase_note");
    assert_eq!(ack, "{\"event\":\"ok\"}", "ack: {ack}");

    let vivo = comando(&control, "status");
    assert!(vivo.contains("\"phase_note\""), "status: {vivo}");

    let parado = comando(&control, "stop");
    assert!(
        parado.is_empty() || parado.contains("\"ok\""),
        "stop: {parado}"
    );
    assert!(filho.esperar().unwrap().success());

    // O que o ack prometeu está no arquivo, na posição em que foi marcado.
    let resumo = verificar(&captura).unwrap();
    assert_eq!(
        resumo.marcas,
        vec!["capture_start", "phase_note", "capture_stop"]
    );
    let log = std::fs::read_to_string(&eventos).unwrap();
    assert!(
        log.contains("\"event\":\"marked\",\"name\":\"phase_note\""),
        "eventos:\n{log}"
    );
    let _ = std::fs::remove_dir_all(&raiz);
}

fn valor_json(linha: &str, chave: &str) -> String {
    let agulha = format!("\"{chave}\":\"");
    let inicio = linha
        .find(&agulha)
        .unwrap_or_else(|| panic!("{chave} em {linha}"))
        + agulha.len();
    let resto = &linha[inicio..];
    resto[..resto.find('"').unwrap()].to_string()
}

#[test]
fn binario_grava_eventos_no_arquivo_da_sessao() {
    let peer_addr = subir_peer_eco();
    let raiz = raiz_temp("eventos");
    let eventos = raiz.join("s").join("events.jsonl");
    let mut filho = subir_ecap(&raiz, peer_addr, &eventos);
    let (listen, control) = ler_pronto(&mut filho);
    conectar_e_ecoar(&listen);

    // Como a CLI: uma conexão por comando.
    let comandar = |cmd: &str| -> String { comandar_no_controle(&control, cmd) };

    let resposta = comandar("status");
    assert!(
        resposta.contains("\"client_connected\":true"),
        "status: {resposta}"
    );
    let ack = comandar("mark handshake_end");
    assert!(ack.contains("\"ok\""), "mark: {ack}");
    // O `ok` pode não chegar se a sessão terminar antes; o arquivo de eventos é a prova durável.
    let parado = comandar("stop");
    assert!(
        parado.is_empty() || parado.contains("\"ok\""),
        "stop: {parado}"
    );

    assert!(filho.esperar().unwrap().success());

    // O arquivo de eventos tem o fluxo inteiro, inclusive o `closed` que antes se perdia no pipe.
    let log = std::fs::read_to_string(&eventos).expect("events.jsonl criado pelo ECAP");
    for esperado in [
        "\"event\":\"ready\"",
        "\"event\":\"status\"",
        "\"event\":\"marked\"",
        "\"name\":\"handshake_end\"",
        "\"event\":\"stopping\"",
        "\"event\":\"closed\"",
    ] {
        assert!(log.contains(esperado), "faltou {esperado} em:\n{log}");
    }
    assert!(log.contains("\"complete\":true"), "{log}");
    let _ = std::fs::remove_dir_all(&raiz);
}

/// Peer loopback que devolve o que recebe e fica aberto enquanto durar a sessão.
fn subir_peer_eco() -> std::net::SocketAddr {
    use std::io::{Read, Write};

    let peer = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).unwrap();
    let peer_addr = peer.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = peer.accept() {
            let mut buf = [0u8; 16];
            if let Ok(n) = s.read(&mut buf) {
                let _ = s.write_all(&buf[..n]);
                let _ = s.flush();
            }
            std::thread::sleep(Duration::from_millis(600));
        }
    });
    peer_addr
}

/// Sobe o binário do ECAP com a raiz, o peer e o arquivo de eventos da sessão.
fn subir_ecap(
    raiz: &std::path::Path,
    peer_addr: std::net::SocketAddr,
    eventos: &std::path::Path,
) -> ProcessoEcap {
    use std::process::{Command, Stdio};

    ProcessoEcap::novo(
        Command::new(env!("CARGO_BIN_EXE_wyd-capture-endpoint"))
            .arg("--capture-root")
            .arg(raiz)
            .arg("--peer")
            .arg(peer_addr.to_string())
            .arg("--session-id")
            .arg("s")
            .arg("--control")
            .arg("127.0.0.1:0")
            .arg("--events")
            .arg(eventos)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    )
}

/// Lê a primeira linha do ECAP e devolve `listen` e `control`.
fn ler_pronto(filho: &mut ProcessoEcap) -> (String, String) {
    use std::io::{BufRead, BufReader};

    let stdout = filho.crianca().stdout.take().unwrap();
    let mut leitor = BufReader::new(stdout);
    let mut pronto = String::new();
    leitor.read_line(&mut pronto).unwrap();
    assert!(pronto.contains("\"ready\""), "primeira linha: {pronto}");
    (
        valor_json(&pronto, "listen"),
        valor_json(&pronto, "control"),
    )
}

/// Conecta um cliente no `listen` e confere o eco de 4 bytes.
fn conectar_e_ecoar(listen: &str) {
    use std::io::{Read, Write};

    let mut cliente = TcpStream::connect(listen).unwrap();
    cliente.write_all(b"ping").unwrap();
    cliente.flush().unwrap();
    let mut eco = [0u8; 4];
    cliente.read_exact(&mut eco).unwrap();
    assert_eq!(&eco, b"ping");
}

/// Um comando por conexão no canal de controle, como a CLI faz.
fn comandar_no_controle(control: &str, cmd: &str) -> String {
    use std::io::{BufRead, BufReader, Write};

    let s = TcpStream::connect(control).unwrap();
    let mut escritor = s.try_clone().unwrap();
    let mut leitor = BufReader::new(s);
    escritor.write_all(cmd.as_bytes()).unwrap();
    escritor.write_all(b"\n").unwrap();
    escritor.flush().unwrap();
    let mut linha = String::new();
    let _ = leitor.read_line(&mut linha);
    linha
}

/// Espera um `Closed` do ECAP dentro do limite, ignorando os eventos anteriores.
fn esperar_closed(rx: &mpsc::Receiver<Evento>, limite: Duration) -> bool {
    let prazo = Instant::now() + limite;
    loop {
        let Some(restante) = prazo.checked_duration_since(Instant::now()) else {
            return false;
        };
        if restante.is_zero() {
            return false;
        }
        match rx.recv_timeout(restante) {
            Ok(Evento::Closed { .. }) => return true,
            Ok(_) => continue,
            Err(_) => return false,
        }
    }
}

#[test]
fn peer_eof_encerra_sessao_com_incompleta() {
    let peer = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).unwrap();
    let peer_addr = peer.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((s, _)) = peer.accept() {
            drop(s);
        }
    });
    let sessao = subir_sessao([127, 0, 0, 1], "peer-eof", peer_addr);
    let _cliente = TcpStream::connect(&sessao.listen).unwrap();
    let SessaoViva {
        tx_ctrl,
        rx_ev,
        join,
        raiz,
        ..
    } = sessao;
    if !esperar_closed(&rx_ev, Duration::from_secs(1)) {
        let ack = parar(&tx_ctrl);
        let resumo = join.join().unwrap().unwrap();
        let _ = ack.recv_timeout(Duration::from_secs(5));
        let _ = std::fs::remove_dir_all(&raiz);
        panic!(
            "peer EOF não encerrou a sessão: motivo={} marcas={:?}",
            resumo.motivo, resumo.marcas
        );
    }
    let resumo = join.join().unwrap().unwrap();
    assert_eq!(resumo.motivo, "peer_eof");
    assert!(!resumo.completo);
    assert!(resumo.marcas.iter().any(|m| m == "peer_eof"));
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn cliente_eof_limita_drenagem_e_encerra_sessao() {
    let peer = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).unwrap();
    let peer_addr = peer.local_addr().unwrap();
    let (tx_peer, rx_peer) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        if let Ok((_s, _)) = peer.accept() {
            let _ = rx_peer.recv();
        }
    });
    let sessao = subir_sessao([127, 0, 0, 1], "drenagem", peer_addr);
    let cliente = TcpStream::connect(&sessao.listen).unwrap();
    let SessaoViva {
        tx_ctrl,
        rx_ev,
        join,
        raiz,
        ..
    } = sessao;
    loop {
        match rx_ev.recv_timeout(Duration::from_secs(5)).unwrap() {
            Evento::Status { estado } if estado == "proxying" => break,
            _ => continue,
        }
    }
    let inicio = Instant::now();
    drop(cliente);
    if !esperar_closed(&rx_ev, Duration::from_secs(7)) {
        let ack = parar(&tx_ctrl);
        let resumo = join.join().unwrap().unwrap();
        let _ = ack.recv_timeout(Duration::from_secs(5));
        let _ = tx_peer.send(());
        let _ = std::fs::remove_dir_all(&raiz);
        panic!(
            "cliente EOF não encerrou no limite de drenagem: motivo={} marcas={:?}",
            resumo.motivo, resumo.marcas
        );
    }
    let resumo = join.join().unwrap().unwrap();
    let decorrido = inicio.elapsed();
    let _ = tx_peer.send(());
    assert_eq!(resumo.motivo, "client_eof");
    assert!(!resumo.completo);
    assert!(resumo.marcas.iter().any(|m| m == "client_eof"));
    assert!(!resumo.marcas.iter().any(|m| m == "peer_eof"));
    assert!(
        decorrido >= Duration::from_secs(4) && decorrido < Duration::from_secs(7),
        "drenagem fora do limite de 5 s: {decorrido:?}"
    );
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn controle_ocioso_nao_prende_outro_comando() {
    let raiz = raiz_temp("controle-ocioso");
    let eventos = raiz.join("s").join("events.jsonl");
    let mut filho = subir_ecap(&raiz, "127.0.0.1:9".parse().unwrap(), &eventos);
    let (_listen, control) = ler_pronto(&mut filho);
    let ocioso = TcpStream::connect(&control).unwrap();
    let mut cliente = TcpStream::connect(&control).unwrap();
    cliente
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    cliente.write_all(b"status\n").unwrap();
    cliente.flush().unwrap();
    let mut leitor = std::io::BufReader::new(cliente);
    let mut linha = String::new();
    let leitura = std::io::BufRead::read_line(&mut leitor, &mut linha);
    assert!(
        leitura.is_ok() && linha.contains("\"event\":\"status\""),
        "controle ocioso atrasou o status: leitura={leitura:?} linha={linha:?}"
    );
    drop(ocioso);
    let parado = comando(&control, "stop");
    assert!(
        parado.is_empty() || parado.contains("\"ok\""),
        "stop: {parado}"
    );
    assert!(filho.esperar().unwrap().success());
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn linha_de_controle_sem_tamanho_nao_prende_o_canal() {
    let raiz = raiz_temp("controle-linha");
    let eventos = raiz.join("s").join("events.jsonl");
    let mut filho = subir_ecap(&raiz, "127.0.0.1:9".parse().unwrap(), &eventos);
    let (_listen, control) = ler_pronto(&mut filho);
    let mut cliente = TcpStream::connect(&control).unwrap();
    cliente
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();
    cliente.write_all(&vec![b'a'; 4097]).unwrap();
    cliente.flush().unwrap();
    let mut leitor = std::io::BufReader::new(cliente);
    let mut linha = String::new();
    let leitura = std::io::BufRead::read_line(&mut leitor, &mut linha);
    assert!(
        leitura.is_ok() && !linha.is_empty(),
        "linha sem teto prendeu o controle: leitura={leitura:?}"
    );
    let parado = comando(&control, "stop");
    assert!(
        parado.is_empty() || parado.contains("\"ok\""),
        "stop: {parado}"
    );
    assert!(filho.esperar().unwrap().success());
    let _ = std::fs::remove_dir_all(&raiz);
}
