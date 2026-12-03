//! Erros tipados do transporte e da sessão (`RF-NET-003`, `RF-NET-005`).
//!
//! O erro nasce no `wyd-net`, nunca no domínio: bytes crus e offsets não atravessam a
//! fronteira. A classificação é estável para que o chamador escolha entre recuperar e
//! fechar a conexão sem inspecionar texto.

use std::fmt;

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
    }
}
