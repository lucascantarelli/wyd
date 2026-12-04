//! ECAP — endpoint de captura local (`endpoint-de-captura.md` §2–§4).
//!
//! Escuta **só** em `127.0.0.1`, com porta efêmera (`:0`) ou fixa — o cliente 7662 disca **8281**
//! da célula do canal (`X11`/`H4`), então a captura real usa `127.0.0.1:8281`. Aceita **uma** conexão,
//! conecta ao peer (também loopback) e retransmite os dois sentidos gravando `capture.wydcap`. Não
//! interpreta frame, opcode, `KeyWord`, `CheckSum` ou texto: move bytes e registra.

use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use super::hash::sha256_hex;
use super::wydcap::{self, Cabecalho, Gravador, Resumo};

/// Erro do ECAP.
#[derive(Debug)]
pub enum Erro {
    /// Falha de I/O.
    Io(std::io::Error),
    /// Bind fora de loopback (inclui `0.0.0.0`/`::`).
    Bind(String),
    /// Cliente ou peer fora de loopback.
    Seguranca(String),
    /// Peer inválido.
    Peer(String),
    /// Caminho de captura dentro do repositório.
    Config(String),
    /// Erro do formato de captura.
    Cap(wydcap::ErroCap),
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "E_IO: {e}"),
            Self::Bind(m) => write!(f, "E_BIND: {m}"),
            Self::Seguranca(m) => write!(f, "E_SECURITY: {m}"),
            Self::Peer(m) => write!(f, "E_PEER: {m}"),
            Self::Config(m) => write!(f, "E_CONFIG: {m}"),
            Self::Cap(e) => write!(f, "E_IO: {e}"),
        }
    }
}

impl std::error::Error for Erro {}
impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<wydcap::ErroCap> for Erro {
    fn from(e: wydcap::ErroCap) -> Self {
        Self::Cap(e)
    }
}

/// Comando de controle vindo da CLI.
#[derive(Debug, Clone)]
pub enum Comando {
    /// Consulta estado; o ECAP responde pelo canal indicado.
    Status {
        /// Canal da resposta, com o estado no instante da consulta.
        responder: Sender<Estado>,
    },
    /// Marca um evento (`handshake_end`, `phase_note`).
    Mark(String),
    /// Encerramento gracioso; o ack só sai depois de `capture_stop` e do `END`.
    Stop {
        /// Canal do ack, com o resumo já finalizado.
        responder: Sender<Resumo>,
    },
    /// Aborta sem prometer captura completa; o ack só sai depois do `END`.
    Abort {
        /// Canal do ack, com o resumo já finalizado.
        responder: Sender<Resumo>,
    },
}

/// Estado vivo da sessão, respondido ao `status` do canal de controle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estado {
    /// `listening`, `proxying` ou `stopping`.
    pub fase: String,
    /// Já existe cliente conectado nesta sessão.
    pub cliente_conectado: bool,
    /// Bytes cliente → servidor gravados até agora.
    pub bytes_c2s: u64,
    /// Bytes servidor → cliente gravados até agora.
    pub bytes_s2c: u64,
    /// Registros gravados até agora (sem o `END`).
    pub registros: u64,
    /// Marcas gravadas até agora, em ordem.
    pub marcas: Vec<String>,
    /// Tempo decorrido desde o início da sessão.
    pub decorrido_ms: u64,
    /// Sessão desta captura.
    pub session_id: String,
    /// Caminho do `capture.wydcap` em gravação.
    pub capture: String,
}

/// Evento emitido pelo ECAP para a CLI (linha JSON).
#[derive(Debug, Clone)]
pub enum Evento {
    /// Pronto para receber o cliente.
    Ready {
        /// Endereço `127.0.0.1:<porta>`.
        listen: String,
        /// Sessão.
        session_id: String,
        /// Caminho do bruto.
        caminho: PathBuf,
        /// Endereço do canal de controle.
        control: String,
    },
    /// Marca registrada.
    Marked {
        /// Nome do evento.
        name: String,
        /// Sequência.
        seq: u64,
    },
    /// Estado corrente.
    Status {
        /// `listening|proxying|stopping|closed`.
        estado: String,
    },
    /// Encerrando.
    Stopping,
    /// Fechado com o resultado.
    Closed {
        /// Captura completa.
        completo: bool,
        /// Motivo.
        motivo: String,
    },
    /// Erro.
    Erro(String),
}

/// Configuração de uma sessão de captura.
#[derive(Debug, Clone)]
pub struct Config {
    /// Raiz fora do repositório.
    pub capture_root: PathBuf,
    /// Peer loopback (`127.0.0.1:<porta>`).
    pub peer: String,
    /// Cenário (`A1`, `A2`, `B`, `C`).
    pub scenario: String,
    /// Sessão.
    pub session_id: String,
    /// Caminho do cliente (bruto fora do git).
    pub client_path: String,
    /// SHA-256 do cliente.
    pub client_sha256: String,
    /// Tamanho do cliente.
    pub client_size: u64,
    /// Operador.
    pub operator: String,
    /// Endereço do canal de controle (vazio quando não há).
    pub control: String,
    /// Endereço literal de escuta, só loopback (`127.0.0.1:0` ou `127.0.0.1:8281`).
    pub listen: String,
}

impl Config {
    /// Limites da spec §2: 30 s sem cliente, 120 s de sessão, 20 s ociosa.
    ///
    /// A captura manual com o cliente 7662 precisa de mais tempo (UAC, login e clique em
    /// `Conectar`), então os três aceitam override por ambiente; ausente ou inválido, vale o padrão
    /// da spec.
    pub fn limites() -> (Duration, Duration, Duration) {
        (
            limite_de("WYD_CAPTURE_SEM_CLIENTE_SECS", 30),
            limite_de("WYD_CAPTURE_MAX_SESSAO_SECS", 120),
            limite_de("WYD_CAPTURE_OCIOSO_SECS", 20),
        )
    }
}

/// Porta do `serv00.htm` local: só a captura real (8281) publica o status; as portas efêmeras
/// dos testes não disputam a 80.
fn porta_de_status(listen: SocketAddr) -> Option<u16> {
    (listen.port() == 8281).then_some(80)
}

/// Eco da sonda UDP do cliente: devolve o mesmo datagrama para a origem.
fn eco_udp(socket: UdpSocket) {
    let mut buf = [0u8; 64];
    while let Ok((n, origem)) = socket.recv_from(&mut buf) {
        let _ = socket.send_to(&buf[..n], origem);
    }
}

/// `serv00.htm` mínimo: um contador por linha, sem vírgula (dois canais do grupo 1).
fn servir_status(listener: TcpListener) {
    let corpo = crate::status::render_status_body(&[0, 0]);
    for conexao in listener.incoming() {
        let Ok(mut conexao) = conexao else { break };
        let mut pedido = [0u8; 1024];
        let _ = conexao.read(&mut pedido);
        let resposta = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
            corpo.len()
        );
        let _ = conexao.write_all(resposta.as_bytes());
        let _ = conexao.flush();
    }
}

/// Um limite: ambiente com inteiro de segundos `>= 1` ou o padrão da spec.
fn limite_de(nome: &str, padrao: u64) -> Duration {
    limite(std::env::var(nome).ok().as_deref(), padrao)
}

/// Interpreta o override; valor vazio, não numérico ou zero cai no padrão.
fn limite(valor: Option<&str>, padrao: u64) -> Duration {
    valor
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|v| *v >= 1)
        .map(Duration::from_secs)
        .unwrap_or_else(|| Duration::from_secs(padrao))
}

/// Parseia e exige escuta loopback; `0.0.0.0`, `::`, hostname e rede são `E_BIND`.
pub fn validar_listen(listen: &str) -> Result<SocketAddr, Erro> {
    let addr: SocketAddr = listen
        .parse()
        .map_err(|_| Erro::Bind(format!("listen não é IP:porta literal: {listen}")))?;
    if !addr.ip().is_loopback() {
        return Err(Erro::Bind(format!("listen fora de loopback: {addr}")));
    }
    Ok(addr)
}

/// Parseia e exige peer loopback; DNS e endereço remoto são `E_PEER`.
pub fn validar_peer(peer: &str) -> Result<SocketAddr, Erro> {
    let addr: SocketAddr = peer
        .parse()
        .map_err(|_| Erro::Peer(format!("peer não é um IP:porta literal: {peer}")))?;
    if !addr.ip().is_loopback() {
        return Err(Erro::Peer(format!("peer não é loopback: {addr}")));
    }
    Ok(addr)
}

/// Verdadeiro quando o caminho está sob um worktree git (`.git` em algum ancestral).
pub fn dentro_de_repositorio(caminho: &Path) -> bool {
    let mut atual = caminho
        .canonicalize()
        .unwrap_or_else(|_| caminho.to_path_buf());
    loop {
        if atual.join(".git").exists() {
            return true;
        }
        match atual.parent() {
            Some(p) => atual = p.to_path_buf(),
            None => return false,
        }
    }
}

fn loopback(ip: IpAddr) -> bool {
    ip.is_loopback()
}

/// Fotografia do gravador para responder `status` sem tocar no arquivo.
fn estado_atual(
    fase: &str,
    cliente_conectado: bool,
    gravador: &Gravador,
    inicio: Instant,
    sessao: &str,
    caminho: &Path,
) -> Estado {
    let (bytes_c2s, bytes_s2c) = gravador.bytes_por_sentido();
    Estado {
        fase: fase.to_string(),
        cliente_conectado,
        bytes_c2s,
        bytes_s2c,
        registros: gravador.registros(),
        marcas: gravador.marcas().to_vec(),
        decorrido_ms: u64::try_from(inicio.elapsed().as_millis()).unwrap_or(u64::MAX),
        session_id: sessao.to_string(),
        capture: caminho.display().to_string(),
    }
}

/// Executa uma sessão: escuta, aceita um cliente, retransmite ao peer e grava o bruto.
pub fn capturar(
    cfg: Config,
    controle: Receiver<Comando>,
    eventos: Sender<Evento>,
) -> Result<Resumo, Erro> {
    let peer_addr = validar_peer(&cfg.peer)?;
    if dentro_de_repositorio(&cfg.capture_root) {
        return Err(Erro::Config(format!(
            "capture-root dentro do repositório: {}",
            cfg.capture_root.display()
        )));
    }
    let listen_addr = validar_listen(&cfg.listen)?;
    // TCP e UDP precisam da MESMA porta: o cliente 7662 só habilita `Conectar` quando o eco UDP
    // de 4 bytes volta da mesma porta do CPSock. No Windows, a porta efêmera sorteada pelo TCP
    // pode cair numa faixa reservada do Hyper-V para UDP (erro 10013); nesse caso, e só quando o
    // chamador pediu porta `0`, sorteia outra. Porta fixa continua falhando na primeira tentativa.
    let (listener, listen, sonda) = {
        let mut ultimo = None;
        let mut escolhido = None;
        let porta_fixa = listen_addr.port();
        for tentativa in 0..64 {
            // Depois de quatro sorteios efêmeros, tenta uma faixa fora das exclusões do
            // Hyper-V (que no Windows cobrem quase todo o 615xx); a porta explícita também
            // precisa estar livre no TCP e no UDP.
            let porta = if porta_fixa == 0 && tentativa >= 4 {
                20_000 + ((tentativa * 37) % 10_000) as u16
            } else {
                porta_fixa
            };
            let addr = SocketAddr::new(listen_addr.ip(), porta);
            let listener = match TcpListener::bind(addr) {
                Ok(listener) => listener,
                Err(e) if porta_fixa == 0 => {
                    ultimo = Some((addr, e));
                    continue;
                }
                Err(e) => return Err(Erro::Bind(format!("{addr}: {e}"))),
            };
            let listen = listener.local_addr()?;
            match UdpSocket::bind(listen) {
                Ok(sonda) => {
                    escolhido = Some((listener, listen, sonda));
                    break;
                }
                Err(e) if porta_fixa == 0 => ultimo = Some((listen, e)),
                Err(e) => return Err(Erro::Bind(format!("udp {listen}: {e}"))),
            }
        }
        escolhido.ok_or_else(|| {
            let (listen, erro) = ultimo.expect("ao menos uma tentativa de bind");
            Erro::Bind(format!("udp {listen}: {erro}"))
        })?
    };
    std::thread::spawn(move || eco_udp(sonda));
    // A célula 0 do `serverlist.bin` é a URL de status, buscada na porta 80. Só a captura real
    // (8281) serve o `serv00.htm`; portas efêmeras dos testes não disputam a 80.
    if let Some(porta) = porta_de_status(listen) {
        let status = TcpListener::bind(("127.0.0.1", porta))
            .map_err(|e| Erro::Bind(format!("status 127.0.0.1:{porta}: {e}")))?;
        std::thread::spawn(move || servir_status(status));
    }
    let sessao = cfg.session_id.clone();
    let caminho = wydcap::caminho_bruto(&cfg.capture_root, &sessao);
    let (max_sem_cliente, max_sessao, max_ocioso) = Config::limites();

    let cabecalho = Cabecalho {
        session_id: sessao.clone(),
        scenario: cfg.scenario.clone(),
        started_at_utc: agora_utc(),
        client_path: cfg.client_path.clone(),
        client_sha256: cfg.client_sha256.clone(),
        client_size: cfg.client_size,
        ecap_version: env!("CARGO_PKG_VERSION").to_string(),
        peer_kind: "A".into(),
        peer_endpoint: cfg.peer.clone(),
        listen_endpoint: listen.to_string(),
        operator: cfg.operator.clone(),
        capture_tool_version: "0.1.0".into(),
    };
    let mut gravador = Gravador::criar(&caminho, &cabecalho)?;
    gravador.marca("capture_start")?;
    let _ = eventos.send(Evento::Ready {
        listen: listen.to_string(),
        session_id: sessao.clone(),
        caminho: caminho.clone(),
        control: cfg.control.clone(),
    });

    // Aceita exatamente um cliente; 30 s sem cliente encerra.
    listener.set_nonblocking(true)?;
    let inicio = Instant::now();
    let mut cliente: Option<TcpStream> = None;
    while inicio.elapsed() < max_sem_cliente {
        while let Ok(cmd) = controle.try_recv() {
            match cmd {
                Comando::Status { responder } => {
                    let _ = responder.send(estado_atual(
                        "listening",
                        false,
                        &gravador,
                        inicio,
                        &sessao,
                        &caminho,
                    ));
                }
                Comando::Abort { responder } => {
                    gravador.marca("capture_stop")?;
                    gravador.fim(false, "abort", &cfg.client_sha256)?;
                    let _ = eventos.send(Evento::Closed {
                        completo: false,
                        motivo: "abort".into(),
                    });
                    let resumo = wydcap::verificar(&caminho)?;
                    let _ = responder.send(resumo.clone());
                    return Ok(resumo);
                }
                Comando::Mark(nome) => {
                    // Grava de verdade na escuta: o `ok` do canal de controle não é vazio.
                    gravador.marca(&nome)?;
                    let _ = eventos.send(Evento::Marked {
                        name: nome,
                        seq: gravador.seq(),
                    });
                }
                Comando::Stop { responder } => {
                    // Sem cliente ainda: encerra já, com `stop`, em vez de esperar os 30 s.
                    let _ = eventos.send(Evento::Stopping);
                    gravador.marca("capture_stop")?;
                    gravador.fim(false, "stop", &cfg.client_sha256)?;
                    let _ = eventos.send(Evento::Closed {
                        completo: false,
                        motivo: "stop".into(),
                    });
                    let resumo = wydcap::verificar(&caminho)?;
                    let _ = responder.send(resumo.clone());
                    return Ok(resumo);
                }
            }
        }
        match listener.accept() {
            Ok((stream, addr)) => {
                if !loopback(addr.ip()) {
                    let _ = eventos.send(Evento::Erro(format!("E_SECURITY: cliente {addr}")));
                    continue;
                }
                listener.set_nonblocking(false)?;
                cliente = Some(stream);
                break;
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(Erro::Io(e)),
        }
    }
    let Some(c) = cliente else {
        gravador.marca("timeout")?;
        gravador.fim(false, "sem_cliente", &cfg.client_sha256)?;
        let _ = eventos.send(Evento::Closed {
            completo: false,
            motivo: "sem_cliente".into(),
        });
        return Ok(wydcap::verificar(&caminho)?);
    };
    drop(listener);
    gravador.marca("client_connected")?;
    let p = TcpStream::connect(peer_addr).map_err(|e| Erro::Peer(format!("{peer_addr}: {e}")))?;
    if !loopback(p.peer_addr().map_err(Erro::Io)?.ip()) {
        return Err(Erro::Seguranca("peer não é loopback".into()));
    }
    gravador.marca("peer_connected")?;
    let _ = eventos.send(Evento::Status {
        estado: "proxying".into(),
    });

    let (tx, rx) = std::sync::mpsc::channel::<Bruto>();
    // Guardas de fechamento: os pumps seguem donos dos sockets, então o laço principal precisa de
    // clones para encerrar os dois lados quando a sessão termina. Sem isto, o peer só descobriria o
    // fim pela ociosidade (120 s) e o teste ficaria pendurado no `join`.
    let cliente_fim = c.try_clone()?;
    let peer_fim = p.try_clone()?;
    let c2 = c.try_clone()?;
    let p2 = p.try_clone()?;
    let tx2 = tx.clone();
    std::thread::spawn(move || bombear(c2, p2, super::wydcap::DIR_C2S, tx2));
    let tx3 = tx.clone();
    std::thread::spawn(move || bombear(p, c, super::wydcap::DIR_S2C, tx3));

    let mut ultimo_byte = Instant::now();
    let mut handshake = false;
    let mut motivo = String::from("stop");
    let mut parar = false;
    // Ack de `stop`/`abort`: só é enviado depois de `fim` e da verificação.
    let mut ack_final: Option<Sender<Resumo>> = None;
    while !parar {
        if inicio.elapsed() > max_sessao {
            motivo = "timeout_sessao".into();
            break;
        }
        if ultimo_byte.elapsed() > max_ocioso {
            motivo = "timeout_ocioso".into();
            break;
        }
        while let Ok(cmd) = controle.try_recv() {
            match cmd {
                Comando::Status { responder } => {
                    let _ = responder.send(estado_atual(
                        "proxying", true, &gravador, inicio, &sessao, &caminho,
                    ));
                }
                Comando::Mark(nome) => {
                    gravador.marca(&nome)?;
                    if nome == "handshake_end" {
                        handshake = true;
                    }
                    let _ = eventos.send(Evento::Marked {
                        name: nome,
                        seq: gravador.seq(),
                    });
                }
                Comando::Stop { responder } => {
                    let _ = eventos.send(Evento::Stopping);
                    ack_final = Some(responder);
                    parar = true;
                    break;
                }
                Comando::Abort { responder } => {
                    motivo = "abort".into();
                    ack_final = Some(responder);
                    parar = true;
                    break;
                }
            }
        }
        if parar {
            break;
        }
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Bruto::Dado(dir, bytes)) => {
                gravador.dado(dir, &bytes)?;
                ultimo_byte = Instant::now();
            }
            Ok(Bruto::Eof(dir)) => {
                let nome = if dir == super::wydcap::DIR_C2S {
                    "client_eof"
                } else {
                    "peer_eof"
                };
                gravador.marca(nome)?;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    // Fecha os dois lados antes do `END`: o cliente e o peer veem EOF, e um peer local encerra na
    // hora em vez de esperar a ociosidade.
    let _ = cliente_fim.shutdown(std::net::Shutdown::Both);
    let _ = peer_fim.shutdown(std::net::Shutdown::Both);

    let (b_c2s, b_s2c) = gravador.bytes_por_sentido();
    let completo = handshake && b_c2s > 0 && b_s2c > 0 && motivo == "stop";
    if motivo == "stop" {
        gravador.marca("capture_stop")?;
    } else {
        gravador.marca(&motivo)?;
    }
    gravador.fim(completo, &motivo, &cfg.client_sha256)?;
    let resumo = wydcap::verificar(&caminho)?;
    let _ = eventos.send(Evento::Closed { completo, motivo });
    if let Some(responder) = ack_final {
        let _ = responder.send(resumo.clone());
    }
    Ok(resumo)
}

enum Bruto {
    Dado(u8, Vec<u8>),
    Eof(u8),
}

fn bombear(mut origem: TcpStream, mut destino: TcpStream, dir: u8, tx: Sender<Bruto>) {
    let mut buf = [0u8; 4096];
    loop {
        match origem.read(&mut buf) {
            Ok(0) => {
                let _ = tx.send(Bruto::Eof(dir));
                let _ = destino.shutdown(std::net::Shutdown::Write);
                break;
            }
            Ok(n) => {
                let _ = tx.send(Bruto::Dado(dir, buf[..n].to_vec()));
                if destino.write_all(&buf[..n]).is_err() {
                    let _ = tx.send(Bruto::Eof(dir));
                    break;
                }
                let _ = destino.flush();
            }
            Err(_) => {
                let _ = tx.send(Bruto::Eof(dir));
                break;
            }
        }
    }
}

/// Instante atual em UTC no formato `AAAA-MM-DDTHH:MM:SSZ`, sem dependência de data.
pub fn agora_utc() -> String {
    let s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    timestamp_utc(s)
}

/// Instante UTC em ISO-8601 (`AAAA-MM-DDTHH:MM:SSZ`), sem dependência de data.
fn timestamp_utc(segundos: u64) -> String {
    let dias = (segundos / 86_400) as i64;
    let dentro = segundos % 86_400;
    let (ano, mes, dia) = data_civil(dias);
    format!(
        "{ano:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}Z",
        dentro / 3_600,
        (dentro % 3_600) / 60,
        dentro % 60
    )
}

/// Ano, mês e dia de um dia contado desde 1970-01-01 (`civil_from_days` de Hinnant).
fn data_civil(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    (if mes <= 2 { ano + 1 } else { ano }, mes as u32, dia as u32)
}

/// SHA-256 de um arquivo, em hexadecimal.
pub fn sha256_arquivo(caminho: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(caminho)?;
    Ok(sha256_hex(&bytes))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn timestamp_utc_e_iso8601() {
        assert_eq!(timestamp_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(timestamp_utc(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(timestamp_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(timestamp_utc(1_767_225_600), "2026-01-01T00:00:00Z");
        assert_eq!(timestamp_utc(1_800_000_000), "2027-01-15T08:00:00Z");
        // 2100 não é bissexto: 2099-12-31 e 2100-03-01 têm de bater.
        assert_eq!(timestamp_utc(4_102_444_800), "2100-01-01T00:00:00Z");
        assert_eq!(timestamp_utc(4_107_542_400), "2100-03-01T00:00:00Z");
    }

    #[test]
    fn limite_usa_override_valido_ou_padrao() {
        assert_eq!(limite(Some("900"), 30), Duration::from_secs(900));
        assert_eq!(limite(Some(" 7 "), 30), Duration::from_secs(7));
        assert_eq!(limite(None, 30), Duration::from_secs(30));
        assert_eq!(limite(Some("0"), 30), Duration::from_secs(30));
        assert_eq!(limite(Some("abc"), 30), Duration::from_secs(30));
        assert_eq!(limite(Some(""), 30), Duration::from_secs(30));
    }

    #[test]
    fn status_so_e_publicado_na_captura_real() {
        assert_eq!(porta_de_status("127.0.0.1:8281".parse().unwrap()), Some(80));
        assert_eq!(porta_de_status("127.0.0.1:0".parse().unwrap()), None);
        assert_eq!(porta_de_status("127.0.0.1:9999".parse().unwrap()), None);
    }

    #[test]
    fn eco_udp_devolve_o_mesmo_datagrama() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let endereco = socket.local_addr().unwrap();
        std::thread::spawn(move || eco_udp(socket));

        let cliente = UdpSocket::bind("127.0.0.1:0").unwrap();
        cliente
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        cliente
            .send_to(&[0x01, 0x02, 0x03, 0x04], endereco)
            .unwrap();
        let mut buf = [0u8; 8];
        let (n, origem) = cliente.recv_from(&mut buf).unwrap();
        assert_eq!(&buf[..n], &[0x01, 0x02, 0x03, 0x04]);
        assert_eq!(origem, endereco);
    }

    #[test]
    fn serv00_responde_dois_contadores_sem_virgula() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = listener.local_addr().unwrap();
        std::thread::spawn(move || servir_status(listener));

        let mut cliente = TcpStream::connect(endereco).unwrap();
        cliente
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        cliente
            .write_all(b"GET /serv00.htm HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
            .unwrap();
        let mut resposta = String::new();
        cliente.read_to_string(&mut resposta).unwrap();
        assert!(resposta.starts_with("HTTP/1.1 200 OK"));
        assert!(resposta.ends_with("0\n0\n"));
        assert!(!resposta.contains(','));
    }

    #[test]
    fn timestamp_utc_preenche_com_zeros() {
        // 2001-01-01T01:01:01Z
        assert_eq!(timestamp_utc(978_310_861), "2001-01-01T01:01:01Z");
    }
}
