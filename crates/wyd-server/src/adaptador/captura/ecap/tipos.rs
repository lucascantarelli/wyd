//! Tipos públicos do ECAP: erro, comandos da CLI, estado e eventos.

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use super::wydcap::{self, Resumo};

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
