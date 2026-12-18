//! Erros tipados do transporte e da sessão (`RF-NET-003`, `RF-NET-005`).
//!
//! O erro nasce no `wyd-net`, nunca no domínio: bytes crus e offsets não atravessam a
//! fronteira. A classificação é estável para que o chamador escolha entre recuperar e
//! fechar a conexão sem inspecionar texto.

use std::fmt;

/// Motivo estável de recusa de admissão, taxa, capacidade ou prazo (`Q-NET-1 = A`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDeRecusa {
    /// Balde de fichas por conexão esgotado.
    RateLimited,
    /// Teto de conexões simultâneas do IP esgotado.
    TooManyPerIp,
    /// Teto total de conexões do shard esgotado.
    TooManyTotal,
    /// Handshake não terminou no prazo medido.
    TimeoutHandshake,
    /// Sessão autenticada ficou ociosa além do prazo medido.
    TimeoutIdle,
}

impl MotivoDeRecusa {
    /// Nome estável usado em log e métrica, sem payload ou endereço pessoal.
    #[must_use]
    pub const fn como_str(self) -> &'static str {
        match self {
            Self::RateLimited => "RateLimited",
            Self::TooManyPerIp => "TooManyPerIp",
            Self::TooManyTotal => "TooManyTotal",
            Self::TimeoutHandshake => "TimeoutHandshake",
            Self::TimeoutIdle => "TimeoutIdle",
        }
    }
}

impl fmt::Display for MotivoDeRecusa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.como_str())
    }
}

/// Erro do transporte ou da sessão.
#[derive(Debug)]
pub enum Erro {
    /// Falha de I/O no socket.
    Io(std::io::Error),
    /// A sessão foi revogada e não pode mais acessar canal.
    SessaoRevogada,
    /// Já existe uma sessão viva para a conta (`RF-NET-006`).
    SessaoDuplicada,
    /// Sessão desconhecida no registro.
    SessaoDesconhecida,
    /// Transição de estado inválida.
    Transicao(String),
    /// Build de cliente fora do alvo 7662 (`RF-NET-005`).
    BuildIncompativel(u16),
    /// Dados acima do limite aceito pelo transporte.
    AcimaDoLimite {
        /// Tamanho recebido.
        recebido: usize,
        /// Tamanho máximo.
        maximo: usize,
    },
    /// Conexão ou operação recusada por limite, capacidade ou prazo.
    Recusa {
        /// Motivo estável da recusa.
        motivo: MotivoDeRecusa,
        /// Teto ou prazo em milissegundos/requisições, conforme o motivo.
        maximo: u32,
    },
    /// Quadro com cabeçalho inválido; o payload não é interpretado.
    PacoteMalformado {
        /// Motivo estável, sem conteúdo do pacote.
        motivo: &'static str,
    },
    /// Operação excedeu o prazo de I/O.
    Timeout {
        /// Nome da operação.
        operacao: &'static str,
    },
    /// Fila de saída cheia: backpressure explícito.
    FilaCheia {
        /// Capacidade da fila.
        maximo: usize,
    },
    /// Parâmetro de configuração inválido.
    Configuracao {
        /// Campo inválido.
        campo: &'static str,
    },
}

impl Erro {
    /// Motivo estável quando o erro é uma recusa tipada.
    #[must_use]
    pub fn motivo(&self) -> Option<MotivoDeRecusa> {
        match self {
            Self::Recusa { motivo, .. } => Some(*motivo),
            _ => None,
        }
    }
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "E_IO: {e}"),
            Self::SessaoRevogada => write!(f, "E_SESSION: sessão revogada"),
            Self::SessaoDuplicada => write!(f, "E_SESSION: conta já possui sessão viva"),
            Self::SessaoDesconhecida => write!(f, "E_SESSION: sessão desconhecida"),
            Self::Transicao(m) => write!(f, "E_SESSION: transição inválida: {m}"),
            Self::BuildIncompativel(b) => {
                write!(f, "E_HANDSHAKE: build {b} incompatível com 7662")
            }
            Self::AcimaDoLimite { recebido, maximo } => {
                write!(f, "E_FRAME: {recebido} bytes acima do limite {maximo}")
            }
            Self::Recusa { motivo, maximo }
                if matches!(
                    motivo,
                    MotivoDeRecusa::TimeoutHandshake | MotivoDeRecusa::TimeoutIdle
                ) =>
            {
                write!(f, "E_TIMEOUT: {motivo} ({maximo} ms)")
            }
            Self::Recusa { motivo, maximo } => {
                write!(f, "E_LIMIT: {motivo} acima de {maximo}")
            }
            Self::PacoteMalformado { motivo } => write!(f, "E_FRAME: malformado ({motivo})"),
            Self::Timeout { operacao } => write!(f, "E_TIMEOUT: {operacao}"),
            Self::FilaCheia { maximo } => write!(f, "E_BACKPRESSURE: fila cheia ({maximo})"),
            Self::Configuracao { campo } => write!(f, "E_CONFIG: {campo} inválido"),
        }
    }
}

impl std::error::Error for Erro {}

impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn exibe_codigo_estavel_sem_payload() {
        assert_eq!(
            Erro::SessaoRevogada.to_string(),
            "E_SESSION: sessão revogada"
        );
        assert!(Erro::BuildIncompativel(7000).to_string().contains("7662"));
        assert!(Erro::AcimaDoLimite {
            recebido: 10,
            maximo: 4
        }
        .to_string()
        .contains("10 bytes"));
        assert_eq!(
            Erro::Recusa {
                motivo: MotivoDeRecusa::RateLimited,
                maximo: 486
            }
            .to_string(),
            "E_LIMIT: RateLimited acima de 486"
        );
        assert_eq!(
            Erro::Recusa {
                motivo: MotivoDeRecusa::TimeoutHandshake,
                maximo: 10_000
            }
            .to_string(),
            "E_TIMEOUT: TimeoutHandshake (10000 ms)"
        );
        assert!(!Erro::PacoteMalformado { motivo: "tamanho" }
            .to_string()
            .contains("payload"));
    }

    #[test]
    fn motivo_tipado_so_aparece_em_recusa() {
        let erro = Erro::Recusa {
            motivo: MotivoDeRecusa::TooManyPerIp,
            maximo: 10,
        };
        assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TooManyPerIp));
        assert_eq!(Erro::SessaoRevogada.motivo(), None);
    }
}
