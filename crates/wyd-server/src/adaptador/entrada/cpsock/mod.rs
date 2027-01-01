//! Login CPSock do binário real — etapa 0 do `EPROD` (issue `#368`).
//!
//! O adaptador fala o handshake medido do cliente 7662: `INITCODE` (4 B), `HEADER` (12 B),
//! corpo ofuscado, checksum estrito e `_MSG_AccountLogin` (`0x020D`). A decisão de aceitar ou
//! recusar fica em `dominio::login` + `aplicacao::autenticar_conta`; aqui ficam só leitura de
//! frame, escrita das respostas medidas e o listener TCP.
//!
//! Recusa (conta inexistente e senha errada) é o mesmo `_MSG_AlreadyPlaying` `0x011C`
//! header-only; aceite é `_MSG_CNFAccountLogin` `0x010A` de 2008 B. A conexão continua aberta
//! após a recusa por [`JANELA_DE_ERRO`] para o cliente desenhar o erro (BUG-01).
//!
//! Desde a `N3`, o listener aplica o perfil medido em `LNET-01` (2026-12-17, §4.6.2 de
//! `medicoes-lnet-01-lbot-03.md`): teto por IP × shard, taxa por conexão e timeouts de
//! handshake/ociosidade, com recusa tipada e contadores no `/metrics`.

mod aceite;
mod acoes;
mod chat;
mod cidade;
mod conexao;
mod controle;
mod conversa;
mod despacho;
mod gm;
mod item_wire;
mod leitura;
mod listener;
mod logout;
mod personagem;
mod pin;
mod rede;
mod regeneracao;
mod resposta;
mod resposta_bau;
mod resposta_comercio;
mod resposta_criacao;
mod resposta_loja;
mod resposta_motion;
mod resposta_npc;
mod resposta_score;
mod resposta_selecao;
mod restart;
mod selecao;
mod servidor;
mod teleporte;
#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_acoes;
#[cfg(test)]
mod testes_cidade;
#[cfg(test)]
mod testes_controle;
#[cfg(test)]
mod testes_conversa;
#[cfg(test)]
mod testes_despacho;
#[cfg(test)]
mod testes_movimento;
#[cfg(test)]
mod testes_movimento_acoes;
#[cfg(test)]
mod testes_personagem;
#[cfg(test)]
mod testes_personagem_criacao;
#[cfg(test)]
mod testes_pin;
#[cfg(test)]
mod testes_pin_encerramento;
#[cfg(test)]
mod testes_rede;
#[cfg(test)]
mod testes_rede_erro;
#[cfg(test)]
mod testes_rede_limites;
#[cfg(test)]
mod testes_resposta;
#[cfg(test)]
mod testes_restart;
#[cfg(test)]
mod testes_selecao;
#[cfg(test)]
mod testes_selecao_erros;
#[cfg(test)]
mod testes_sessao;
#[cfg(test)]
mod testes_teleporte;
#[cfg(test)]
mod testes_troca;
#[cfg(test)]
mod testes_visibilidade;
mod troca;
mod visibilidade;

use std::time::Duration;

pub(crate) use conversa::CentralDeConversa;
pub(crate) use rede::RedeCpsock;
pub(crate) use servidor::servir_listener_com_rede;
pub use servidor::{atender, servir, servir_listener};

/// Alias público do prazo de handshake (`LNET-01` §4.6.2: 10,085 s medidos).
///
/// O valor tem um único dono em `wyd_net::modelo::perfil::TIMEOUT_HANDSHAKE_MS_PADRAO`;
/// este alias é mantido porque a evidência de medição cita o nome `PRAZO_HANDSHAKE`.
pub const PRAZO_HANDSHAKE: Duration =
    Duration::from_millis(wyd_net::modelo::perfil::TIMEOUT_HANDSHAKE_MS_PADRAO);
/// Janela em que a conexão fica aberta depois da recusa (o cliente desenha o erro nela).
pub const JANELA_DE_ERRO: Duration = Duration::from_secs(30);
/// Alias público da ociosidade da sessão autenticada (`LNET-01` §4.6.2: 120,769 s medidos).
///
/// O valor tem um único dono em `wyd_net::modelo::perfil::TIMEOUT_OCIOSO_MS_PADRAO`;
/// este alias é mantido porque a evidência de medição cita o nome `OCIOSIDADE_SESSAO`.
pub const OCIOSIDADE_SESSAO: Duration =
    Duration::from_millis(wyd_net::modelo::perfil::TIMEOUT_OCIOSO_MS_PADRAO);

/// Falha do listener ou de uma conexão.
#[derive(Debug)]
pub enum Erro {
    /// I/O com o cliente (saída, reset, timeout).
    Io(std::io::Error),
    /// Recusa, taxa ou prazo da camada de rede (`wyd-net`).
    Rede(wyd_net::error::Erro),
    /// Enquadramento, ofuscação ou checksum inválidos.
    Frame(String),
    /// Primeiros 4 bytes diferentes de `INITCODE`.
    InitCode(u32),
    /// Versão de cliente fora do gate.
    Versao {
        /// Versão que o cliente declarou no `_MSG_AccountLogin`.
        recebida: i32,
        /// Versão do gate (`PROTOCOL_VERSION`).
        esperada: u16,
    },
    /// Opcode que o login não atende.
    Opcode(u16),
    /// Persistência de sessão recusou ou falhou ao abrir/liberar a sessão.
    Persistencia(String),
}

impl Erro {
    /// Motivo estável quando a recusa vem da camada de rede.
    #[must_use]
    pub fn motivo_recusa(&self) -> Option<wyd_net::error::MotivoDeRecusa> {
        match self {
            Self::Rede(erro) => erro.motivo(),
            _ => None,
        }
    }
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(erro) => write!(f, "io: {erro}"),
            Self::Rede(erro) => write!(f, "rede: {erro}"),
            Self::Frame(motivo) => write!(f, "frame inválido: {motivo}"),
            Self::InitCode(recebido) => write!(f, "INITCODE divergente: {recebido:#010x}"),
            Self::Versao { recebida, esperada } => {
                write!(f, "versão {recebida} fora do gate (esperado {esperada})")
            }
            Self::Opcode(opcode) => write!(f, "opcode sem handler no login: {opcode:#06x}"),
            Self::Persistencia(motivo) => write!(f, "persistência de sessão: {motivo}"),
        }
    }
}

impl std::error::Error for Erro {}

impl From<std::io::Error> for Erro {
    fn from(erro: std::io::Error) -> Self {
        Self::Io(erro)
    }
}

impl From<wyd_net::error::Erro> for Erro {
    fn from(erro: wyd_net::error::Erro) -> Self {
        match erro {
            wyd_net::error::Erro::Io(io) => Self::Io(io),
            outro => Self::Rede(outro),
        }
    }
}
