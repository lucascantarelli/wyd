//! ECAP — endpoint de captura local (`endpoint-de-captura.md` §2–§4).
//!
//! Escuta **só** em `127.0.0.1`, com porta efêmera (`:0`) ou fixa — o cliente 7662 disca **8281**
//! da célula do canal (`X11`/`H4`), então a captura real usa `127.0.0.1:8281`. Aceita **uma** conexão,
//! conecta ao peer (também loopback) e retransmite os dois sentidos gravando `capture.wydcap`. Não
//! interpreta frame, opcode, `KeyWord`, `CheckSum` ou texto: move bytes e registra.

mod config;
mod escuta;
mod hash;
mod relatorio;
mod sessao;
mod tempo;
mod tipos;
pub mod wydcap;

use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

pub use config::Config;
pub use hash::sha256_hex;
pub use tempo::agora_utc;
pub use tipos::{Comando, Erro, Estado, Evento};
pub use wydcap::{verificar, Cabecalho, Gravador, Resumo};

/// Dados de uma sessão junto do gravador, para as fases não repetirem seis argumentos.
struct Contexto<'a> {
    gravador: &'a mut Gravador,
    inicio: Instant,
    sessao: &'a str,
    caminho: &'a Path,
}

impl Contexto<'_> {
    /// Fotografia do gravador para responder `status` sem tocar no arquivo.
    fn estado(&self, fase: &str, cliente_conectado: bool) -> Estado {
        let (bytes_c2s, bytes_s2c) = self.gravador.bytes_por_sentido();
        Estado {
            fase: fase.to_string(),
            cliente_conectado,
            bytes_c2s,
            bytes_s2c,
            registros: self.gravador.registros(),
            marcas: self.gravador.marcas().to_vec(),
            decorrido_ms: u64::try_from(self.inicio.elapsed().as_millis()).unwrap_or(u64::MAX),
            session_id: self.sessao.to_string(),
            capture: self.caminho.display().to_string(),
        }
    }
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

pub(super) fn loopback(ip: IpAddr) -> bool {
    ip.is_loopback()
}

/// Executa uma sessão: escuta, aceita um cliente, retransmite ao peer e grava o bruto.
///
/// A ordem é a da spec: validar, abrir a escuta, escrever o cabeçalho, anunciar `Ready`, esperar
/// um cliente, conectar o peer e só então retransmitir. O fechamento é o mesmo por qualquer saída.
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
    let (listener, listen, sonda) = escuta::abrir_escuta(listen_addr)?;
    escuta::publicar_apoio(listen, sonda)?;

    let sessao = cfg.session_id.clone();
    let caminho = wydcap::caminho_bruto(&cfg.capture_root, &sessao);
    let mut gravador = Gravador::criar(&caminho, &escuta::cabecalho(&cfg, listen, &sessao))?;
    gravador.marca("capture_start")?;
    let _ = eventos.send(Evento::Ready {
        listen: listen.to_string(),
        session_id: sessao.clone(),
        caminho: caminho.clone(),
        control: cfg.control.clone(),
    });

    let mut ctx = Contexto {
        gravador: &mut gravador,
        inicio: Instant::now(),
        sessao: &sessao,
        caminho: &caminho,
    };
    let cliente = match sessao::esperar_cliente(&listener, &controle, &eventos, &mut ctx, &cfg)? {
        sessao::Espera::Cliente(cliente) => cliente,
        sessao::Espera::Encerrada(resumo) => return Ok(resumo),
    };
    drop(listener);
    ctx.gravador.marca("client_connected")?;
    let peer = sessao::abrir_peer(peer_addr)?;
    ctx.gravador.marca("peer_connected")?;
    let _ = eventos.send(Evento::Status {
        estado: "proxying".into(),
    });

    let desfecho = sessao::retransmitir(cliente, peer, &controle, &eventos, &mut ctx)?;
    let (b_c2s, b_s2c) = ctx.gravador.bytes_por_sentido();
    let completo = desfecho.handshake && b_c2s > 0 && b_s2c > 0 && desfecho.motivo == "stop";
    let marca = if desfecho.motivo == "stop" {
        "capture_stop"
    } else {
        desfecho.motivo.as_str()
    };
    let resumo =
        relatorio::fechar_com_aviso(&mut ctx, &cfg, &eventos, marca, completo, &desfecho.motivo)?;
    if let Some(responder) = desfecho.ack {
        let _ = responder.send(resumo.clone());
    }
    Ok(resumo)
}
