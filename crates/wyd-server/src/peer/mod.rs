//! PEER-A1 — peer local de captura da opção A (`endpoint-de-captura.md` §2 e §9).
//!
//! Escuta **só** em loopback, com porta efêmera por padrão (a `8281` é do `ECAP`, não do peer),
//! aceita **uma** conexão e responde ao primeiro frame do CPSock com um `HEADER` de 12 bytes.
//! Não é `EPROD`: não abre banco, não lê DSN, não tem rota de rede e não implementa login,
//! personagem ou opcode.
//!
//! **Os bytes desta resposta são `H`.** O layout do `HEADER` (offset 0 `Size` `u16`, 2 `KeyWord`
//! `u8`, 3 `CheckSum` `u8`, 4 `Type` `u16`, 6 `ID` `u16`, 8 `ClientTick` `u32`) vem da referência
//! legada (`deprecated/crates/wyd-protocol/src/wire/header.rs`, 2026-12-03) e não foi medido no
//! cliente 7662. O peer serve para completar os dois sentidos da captura A1; nenhum comportamento
//! do servidor pode ser concluído a partir dele antes da segunda leitura (`LPRT-10`).
//!
//! A resposta é mínima de propósito: um `HEADER` sem payload, com `KeyWord` e `ID` ecoados do
//! cliente, `Type = 0` e `CheckSum = 0`. Completar o login exigiria os bytes reais do handshake,
//! que é justamente o que a captura precisa medir.

use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

/// Tamanho do `HEADER` do CPSock, em bytes (`H`).
pub const HEADER_SIZE: usize = 12;
/// Maior frame aceito pelo peer; acima disso o primeiro frame é recusado (`H`).
pub const MAX_MESSAGE_SIZE: usize = 8192;
/// Marca da procedência dos bytes do peer: hipótese, não fato.
pub const PROCEDENCIA: &str = "H";
/// Ociosidade padrão depois da resposta: o `ECAP` fecha a sessão antes disso.
pub const OCIOSIDADE_PADRAO: Duration = Duration::from_secs(120);

/// Erro do peer.
#[derive(Debug)]
pub enum Erro {
    /// Falha de I/O.
    Io(std::io::Error),
    /// Bind fora de loopback (inclui `0.0.0.0`/`::`).
    Bind(String),
    /// Conexão aceita que não veio de loopback.
    Seguranca(String),
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "E_IO: {e}"),
            Self::Bind(m) => write!(f, "E_BIND: {m}"),
            Self::Seguranca(m) => write!(f, "E_SECURITY: {m}"),
        }
    }
}

impl std::error::Error for Erro {}
impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// O peer está pronto: endereço efetivo publicado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pronto {
    /// Endereço `127.0.0.1:<porta>` em que o peer escuta.
    pub listen: String,
}

/// O que a sessão do peer moveu.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResumoPeer {
    /// Bytes recebidos do ECAP (cliente → peer).
    pub c2s: u64,
    /// Bytes enviados ao ECAP (peer → cliente).
    pub s2c: u64,
    /// Frames do cliente lidos, incluindo o primeiro.
    pub frames: u64,
}

/// Exige `IP:porta` literal de loopback; hostname e `0.0.0.0` são recusados.
pub fn validar_listen(listen: &str) -> Result<SocketAddr, Erro> {
    let addr: SocketAddr = listen
        .parse()
        .map_err(|_| Erro::Bind(format!("não é IP:porta literal: {listen}")))?;
    if !addr.ip().is_loopback() {
        return Err(Erro::Bind(format!("fora de loopback: {addr}")));
    }
    Ok(addr)
}

/// Resposta ao primeiro `HEADER`: `HEADER` puro, sem payload, com `KeyWord`/`ID` ecoados.
///
/// `Size = 12`, `Type = 0`, `CheckSum = 0`; os quatro bytes mortos ficam como o cliente mandou
/// apenas em `KeyWord` e `ID`, para o cliente reconhecer a sessão. É `H` por definição.
pub fn responder(primeiro: &[u8; HEADER_SIZE]) -> [u8; HEADER_SIZE] {
    let mut r = [0u8; HEADER_SIZE];
    r[0..2].copy_from_slice(&(HEADER_SIZE as u16).to_le_bytes());
    r[2] = primeiro[2];
    r[6..8].copy_from_slice(&primeiro[6..8]);
    r
}

fn loopback_de(addr: SocketAddr) -> bool {
    addr.ip() == IpAddr::from([127, 0, 0, 1])
}

/// Escuta uma conexão, responde o primeiro frame e acompanha o restante até o cliente fechar.
///
/// O `aviso` só recebe [`Pronto`] depois do bind; erro de bind volta como [`Erro`] sem aviso.
/// A porta efêmera (`:0`) é o padrão: o ECAP publica a porta dele, o peer publica a sua.
pub fn servir(listen: &str, aviso: Sender<Pronto>) -> Result<ResumoPeer, Erro> {
    servir_com_ociosidade(listen, aviso, OCIOSIDADE_PADRAO)
}

/// Igual a [`servir`], com ociosidade explícita — o teste usa uma janela curta.
pub fn servir_com_ociosidade(
    listen: &str,
    aviso: Sender<Pronto>,
    ocioso: Duration,
) -> Result<ResumoPeer, Erro> {
    let addr = validar_listen(listen)?;
    let listener = TcpListener::bind(addr).map_err(|e| Erro::Bind(format!("{addr}: {e}")))?;
    let local = listener.local_addr().map_err(Erro::Io)?;
    if !local.ip().is_loopback() {
        return Err(Erro::Bind(format!("bind não-loopback: {local}")));
    }
    let _ = aviso.send(Pronto {
        listen: local.to_string(),
    });

    // `accept` também tem prazo: se o ECAP morrer antes de conectar, o peer não fica preso para
    // sempre esperando um cliente que não vem. É a mesma ociosidade, usada como rede de segurança.
    listener.set_nonblocking(true).map_err(Erro::Io)?;
    let limite_aceite = Instant::now() + ocioso;
    let (mut cliente, origem) = loop {
        match listener.accept() {
            Ok(par) => {
                listener.set_nonblocking(false).map_err(Erro::Io)?;
                break par;
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                if Instant::now() >= limite_aceite {
                    return Ok(ResumoPeer::default());
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => return Err(Erro::Io(e)),
        }
    };
    // No Windows o socket aceito pode herdar o modo não-bloqueante do listener; `read` devolveria
    // `WouldBlock` na primeira leitura e o peer fecharia antes do `HEADER`.
    cliente.set_nonblocking(false).map_err(Erro::Io)?;
    cliente.set_read_timeout(Some(ocioso)).map_err(Erro::Io)?;
    if !loopback_de(origem) {
        return Err(Erro::Seguranca(format!(
            "conexão fora de loopback: {origem}"
        )));
    }

    let mut resumo = ResumoPeer::default();
    let mut header = [0u8; HEADER_SIZE];
    if !ler_ate(&mut cliente, &mut header, &mut resumo.c2s)? {
        return Ok(resumo);
    }
    let size = u16::from_le_bytes([header[0], header[1]]) as usize;
    if (HEADER_SIZE..=MAX_MESSAGE_SIZE).contains(&size) {
        let mut corpo = vec![0u8; size - HEADER_SIZE];
        if !corpo.is_empty() && !ler_ate(&mut cliente, &mut corpo, &mut resumo.c2s)? {
            return Ok(resumo);
        }
        let resposta = responder(&header);
        cliente.write_all(&resposta).map_err(Erro::Io)?;
        cliente.flush().map_err(Erro::Io)?;
        resumo.s2c = resposta.len() as u64;
        resumo.frames = 1;
    }

    // Continua drenando até o cliente fechar: o ECAP precisa do EOF para encerrar o bombeamento
    // e o `stop` da CLI precisa da sessão viva enquanto o operador marca o handshake.
    // Sem tráfego por mais de `ocioso`, o harness encerra: uma captura não fica pendurada num
    // cliente que sumiu, e o `ECAP` já fecha a sessão antes de [`OCIOSIDADE_PADRAO`].
    let mut resto = [0u8; 4096];
    loop {
        match cliente.read(&mut resto) {
            Ok(0) => break,
            Ok(n) => resumo.c2s += n as u64,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                break;
            }
            Err(e) => return Err(Erro::Io(e)),
        }
    }
    Ok(resumo)
}

/// Lê até encher `destino`; devolve `false` se o cliente fechar antes.
fn ler_ate(stream: &mut TcpStream, destino: &mut [u8], contador: &mut u64) -> Result<bool, Erro> {
    let mut lido = 0;
    while lido < destino.len() {
        match stream.read(&mut destino[lido..]) {
            Ok(0) => return Ok(false),
            Ok(n) => {
                lido += n;
                *contador += n as u64;
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(Erro::Io(e)),
        }
    }
    Ok(true)
}

#[cfg(test)]
mod testes {
    use super::*;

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
        let (tx, rx) = std::sync::mpsc::channel();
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
}
