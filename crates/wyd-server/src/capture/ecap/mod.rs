//! ECAP — endpoint de captura local (`endpoint-de-captura.md` §2–§4).
//!
//! Escuta **só** em `127.0.0.1`, com porta efêmera (`:0`) ou fixa — o cliente 7662 disca **8281**
//! da célula do canal (`X11`/`H4`), então a captura real usa `127.0.0.1:8281`. Aceita **uma** conexão,
//! conecta ao peer (também loopback) e retransmite os dois sentidos gravando `capture.wydcap`. Não
//! interpreta frame, opcode, `KeyWord`, `CheckSum` ou texto: move bytes e registra.
//!
//! O código é dividido por fase: `escuta` abre TCP + sonda UDP e publica o `serv00.htm`, `sessao`
//! aceita o cliente e retransmite, `relatorio` fecha o arquivo e `tempo` formata data e hash.
//! `capturar` só encadeia essas fases.

mod escuta;
mod relatorio;
mod sessao;
mod tempo;

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use super::wydcap::{self, Gravador, Resumo};

pub use tempo::{agora_utc, sha256_arquivo};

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

#[cfg(test)]
mod testes {
    use std::time::Duration;

    use super::limite;

    #[test]
    fn limite_usa_override_valido_ou_padrao() {
        assert_eq!(limite(Some("900"), 30), Duration::from_secs(900));
        assert_eq!(limite(Some(" 7 "), 30), Duration::from_secs(7));
        assert_eq!(limite(None, 30), Duration::from_secs(30));
        assert_eq!(limite(Some("0"), 30), Duration::from_secs(30));
        assert_eq!(limite(Some("abc"), 30), Duration::from_secs(30));
        assert_eq!(limite(Some(""), 30), Duration::from_secs(30));
    }
}
