//! Porta de cliente dos bots (`B3`).
//!
//! O caso de uso só conhece a operação de consultar uma rota e obter o status; o
//! transporte concreto (HTTP de processo hoje, CPSock na `B4`) fica no adaptador.
//! O erro é tipificado na porta para que prazo, limite e falha de protocolo não
//! virem uma string livre.

use std::fmt;
use std::time::Duration;

/// Erro tipificado de uma consulta HTTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroHttp {
    /// Falha de conexão que não é prazo.
    Conexao(String),
    /// Prazo de conexão esgotado.
    PrazoConexao,
    /// Falha de escrita na requisição.
    Escrita(String),
    /// Falha de leitura que não é prazo.
    Leitura(String),
    /// Nenhum bloco chegou dentro do prazo de recebimento.
    PrazoRecebimento,
    /// O prazo total da requisição esgotou.
    PrazoTotal,
    /// Cabeçalho da resposta acima do teto.
    CabecalhoGrande {
        /// Teto em bytes.
        limite: usize,
    },
    /// Corpo da resposta acima do teto.
    RespostaGrande {
        /// Teto em bytes.
        limite: usize,
    },
    /// Resposta sem linha de status.
    RespostaVazia,
    /// Linha de status sem código numérico.
    StatusAusente,
    /// Código de status não numérico.
    StatusInvalido(String),
}

impl fmt::Display for ErroHttp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conexao(erro) => write!(f, "conexão: {erro}"),
            Self::PrazoConexao => f.write_str("prazo de conexão esgotado"),
            Self::Escrita(erro) => write!(f, "escrita: {erro}"),
            Self::Leitura(erro) => write!(f, "leitura: {erro}"),
            Self::PrazoRecebimento => f.write_str("prazo de recebimento esgotado"),
            Self::PrazoTotal => f.write_str("prazo total esgotado"),
            Self::CabecalhoGrande { limite } => {
                write!(f, "cabeçalho da resposta excede o limite de {limite} bytes")
            }
            Self::RespostaGrande { limite } => {
                write!(f, "resposta excede o limite de {limite} bytes")
            }
            Self::RespostaVazia => f.write_str("resposta vazia"),
            Self::StatusAusente => f.write_str("status ausente"),
            Self::StatusInvalido(linha) => write!(f, "status inválido: {linha}"),
        }
    }
}

impl std::error::Error for ErroHttp {}

/// Cliente mínimo usado por QA, carga e convivência.
pub trait PortaDeCliente: Send + Sync {
    /// Consulta `rota` e devolve o status da resposta, dentro do prazo total.
    fn status(&self, rota: &str, timeout: Duration) -> Result<u16, ErroHttp>;
}
