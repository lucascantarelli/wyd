//! Escuta do ECAP: bind TCP + sonda UDP na mesma porta, `serv00.htm` e o cabeçalho do arquivo.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, UdpSocket};
use std::time::Duration;

use super::config::Config;
use super::tempo::agora_utc;
use super::tipos::Erro;
use super::wydcap::Cabecalho;

/// Endereço do `serv00.htm` local: o mesmo IP de loopback do `--listen`, na porta 80, somente na
/// captura real (8281). Duas sessões em IPs de loopback distintos publicam cada uma o seu status.
pub(super) fn endereco_de_status(listen: SocketAddr) -> Option<SocketAddr> {
    (listen.port() == 8281).then(|| SocketAddr::new(listen.ip(), 80))
}

/// Abre TCP e UDP na **mesma** porta.
///
/// O cliente 7662 só habilita `Conectar` quando o eco UDP de 4 bytes volta da mesma porta do
/// CPSock. No Windows, a porta efêmera sorteada pelo TCP pode cair numa faixa reservada do
/// Hyper-V para UDP (erro 10013); nesse caso, e só quando o chamador pediu porta `0`, sorteia
/// outra. Porta fixa continua falhando na primeira tentativa.
pub(super) fn abrir_escuta(
    listen_addr: SocketAddr,
) -> Result<(TcpListener, SocketAddr, UdpSocket), Erro> {
    let mut ultimo = None;
    let porta_fixa = listen_addr.port();
    for tentativa in 0..64 {
        // Depois de quatro sorteios efêmeros, tenta uma faixa fora das exclusões do Hyper-V
        // (que no Windows cobrem quase todo o 615xx); a porta explícita também precisa estar
        // livre no TCP e no UDP.
        let porta = if porta_fixa == 0 && tentativa >= 4 {
            20_000 + ((tentativa * 37) % 10_000) as u16
        } else {
            porta_fixa
        };
        let addr = SocketAddr::new(listen_addr.ip(), porta);
        let listener = match TcpListener::bind(addr) {
            Ok(listener) => listener,
            Err(e) if porta_fixa == 0 => {
                ultimo = Some((addr, "tcp", e));
                continue;
            }
            Err(e) => return Err(Erro::Bind(format!("{addr}: {e}"))),
        };
        let listen = listener.local_addr()?;
        match UdpSocket::bind(listen) {
            Ok(sonda) => return Ok((listener, listen, sonda)),
            Err(e) if porta_fixa == 0 => ultimo = Some((listen, "udp", e)),
            Err(e) => return Err(Erro::Bind(format!("udp {listen}: {e}"))),
        }
    }
    let (listen, protocolo, erro) = ultimo.expect("ao menos uma tentativa de bind");
    Err(Erro::Bind(format!("{protocolo} {listen}: {erro}")))
}

/// Sobe os serviços de apoio: eco UDP da sonda e, na captura real, o `serv00.htm` na 80.
pub(super) fn publicar_apoio(listen: SocketAddr, sonda: UdpSocket) -> Result<(), Erro> {
    // A célula 0 do `serverlist.bin` é a URL de status, buscada na porta 80. Só a captura real
    // (8281) serve o `serv00.htm`; portas efêmeras dos testes não disputam a 80. O bind usa o IP
    // de loopback de `--listen` (ex.: `127.0.0.2` na segunda sessão), não um `127.0.0.1` fixo.
    // O bind vem antes de subir o eco UDP: se o status falhar, a sonda é descartada sem thread.
    let status = endereco_de_status(listen)
        .map(|addr| TcpListener::bind(addr).map_err(|e| Erro::Bind(format!("status {addr}: {e}"))))
        .transpose()?;
    std::thread::spawn(move || crate::status::servir_sonda_udp(sonda));
    if let Some(status) = status {
        std::thread::spawn(move || servir_status(status));
    }
    Ok(())
}

/// Cabeçalho do `capture.wydcap` com o que a sessão declarou e o endereço efetivo de escuta.
pub(super) fn cabecalho(cfg: &Config, listen: SocketAddr, sessao: &str) -> Cabecalho {
    Cabecalho {
        session_id: sessao.to_string(),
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
    }
}

/// `serv00.htm` mínimo: um contador por linha, sem vírgula (dois canais do grupo 1).
fn servir_status(listener: TcpListener) {
    let corpo = crate::status::render_status_body(&[0, 0]);
    for conexao in listener.incoming() {
        let Ok(mut conexao) = conexao else { continue };
        let _ = conexao.set_read_timeout(Some(Duration::from_secs(2)));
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

#[cfg(test)]
mod testes {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream, UdpSocket};
    use std::time::{Duration, Instant};

    use super::{abrir_escuta, endereco_de_status, servir_status};
    use crate::status::servir_sonda_udp;

    #[test]
    fn status_so_e_publicado_na_captura_real() {
        assert_eq!(
            endereco_de_status("127.0.0.1:8281".parse().unwrap()),
            Some("127.0.0.1:80".parse().unwrap())
        );
        assert_eq!(endereco_de_status("127.0.0.1:0".parse().unwrap()), None);
        assert_eq!(endereco_de_status("127.0.0.1:9999".parse().unwrap()), None);
    }

    #[test]
    fn status_publica_no_mesmo_ip_de_loopback_da_escuta() {
        assert_eq!(
            endereco_de_status("127.0.0.2:8281".parse().unwrap()),
            Some("127.0.0.2:80".parse().unwrap())
        );
        assert_eq!(endereco_de_status("127.0.0.2:0".parse().unwrap()), None);
    }

    #[test]
    fn erro_de_bind_efemero_nomeia_o_protocolo_da_tentativa() {
        let erro = abrir_escuta("192.0.2.1:0".parse().unwrap())
            .expect_err("IP fora de interface local não deve casar");
        let texto = erro.to_string();
        assert!(texto.starts_with("E_BIND: tcp "), "erro: {texto}");
        assert!(!texto.contains("udp"), "erro: {texto}");
    }

    #[test]
    fn eco_udp_devolve_o_mesmo_datagrama() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let endereco = socket.local_addr().unwrap();
        std::thread::spawn(move || servir_sonda_udp(socket));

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
    fn conexao_ociosa_nao_bloqueia_outro_status_e_e_encerrada_pelo_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = listener.local_addr().unwrap();
        std::thread::spawn(move || servir_status(listener));

        let mut ocioso = TcpStream::connect(endereco).unwrap();
        let inicio = Instant::now();
        let mut cliente = TcpStream::connect(endereco).unwrap();
        cliente
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        cliente
            .write_all(b"GET /serv00.htm HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
            .unwrap();
        let mut resposta = String::new();
        cliente.read_to_string(&mut resposta).unwrap();
        let decorrido = inicio.elapsed();
        assert!(resposta.starts_with("HTTP/1.1 200 OK"));
        assert!(resposta.ends_with("0\n0\n"));
        assert!(
            decorrido >= Duration::from_secs(1) && decorrido < Duration::from_secs(5),
            "a conexão ociosa precisa segurar o atendimento só até o timeout: {decorrido:?}"
        );

        ocioso
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let mut consumido = Vec::new();
        ocioso
            .read_to_end(&mut consumido)
            .expect("o timeout deve encerrar a conexão ociosa");
        assert!(String::from_utf8_lossy(&consumido).starts_with("HTTP/1.1 200 OK"));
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
}
