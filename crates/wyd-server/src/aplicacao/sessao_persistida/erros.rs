use std::fmt;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::StoreError;
use wyd_core::porta::persistencia::FalhaDePersistencia;

use crate::dominio::canal_regras::{OrigemDoPapel, PapelDoCanal, RecusaDeEntrada};
use crate::dominio::troca_canal::ErroTroca;

/// Sessão persistida aberta para uma conexão autenticada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessaoAberta {
    /// Identificador da linha em `game.session`.
    pub session_id: SessionId,
    /// Conta dona da sessão resolvida pelo login.
    pub account_id: AccountId,
    /// Login normalizado que originou a sessão (base do token de troca).
    pub login: String,
    /// Slot obrigatório quando a sessão veio de um token de troca.
    pub slot_permitido: Option<i16>,
    /// Papel efetivo do canal no instante da abertura.
    pub papel: PapelDoCanal,
    /// Origem do papel efetivo (banco ou override de ambiente).
    pub origem_papel: OrigemDoPapel,
}

/// Falha ao persistir a sessão de jogo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroSessaoPersistida {
    /// Login autenticado não corresponde a uma conta ativa no banco.
    ContaAusente,
    /// A porta de persistência recusou ou não conseguiu concluir a operação.
    Persistencia(StoreError),
    /// O checkpoint explícito do release devolveu falhas de persistência.
    Checkpoint(Vec<FalhaDePersistencia>),
    /// Sessão com personagem selecionado liberada sem checkpoint injetado.
    CheckpointAusente {
        /// Sessão liberada.
        sessao: SessionId,
        /// Personagem selecionado na sessão.
        personagem: CharacterId,
    },
    /// Sessão com personagem selecionado cujo checkpoint não gravou posição.
    CheckpointSemPosicao {
        /// Sessão liberada.
        sessao: SessionId,
        /// Personagem selecionado na sessão.
        personagem: CharacterId,
    },
    /// Falha ao sincronizar a sessão com o mundo do canal.
    Mundo(String),
    /// Falha ao entregar mensagem na conversa social do canal.
    Conversa(String),
    /// O canal recusou a entrada (inexistente, desabilitado, manutenção ou lotado).
    CanalRecusado(RecusaDeEntrada),
    /// A chave de troca de canal não está configurada neste processo.
    TrocaDesativada,
    /// Token de troca ausente, inválido, expirado ou para outro destino/conta.
    TrocaRecusada(ErroTroca),
    /// O token de troca já foi consumido de forma durável em `game.channel_handoff`.
    TrocaJaUsada,
    /// Canal ou slot de destino inválido para a emissão de troca.
    TrocaAlvoInvalido,
    /// Regra de party recusou a operação (`G-04`).
    Party(wyd_core::dominio::party::ErroDeParty),
    /// Regra de troca entre jogadores recusou a operação (`G-06`).
    Troca(wyd_core::dominio::troca::ErroDeTroca),
    /// Regra de criação do Arch recusou a operação.
    Arch(wyd_core::dominio::arch::ErroDeArch),
}

impl fmt::Display for ErroSessaoPersistida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContaAusente => write!(f, "conta ausente no banco"),
            Self::Persistencia(erro) => write!(f, "{erro:?}"),
            Self::Checkpoint(falhas) => {
                write!(f, "checkpoint da sessão: {} falha(s)", falhas.len())
            }
            Self::CheckpointAusente { sessao, personagem } => write!(
                f,
                "checkpoint ausente na sessão {} com personagem {} selecionado",
                sessao.get(),
                personagem.get()
            ),
            Self::CheckpointSemPosicao { sessao, personagem } => write!(
                f,
                "nenhuma posição persistida no checkpoint da sessão {} com personagem {} selecionado",
                sessao.get(),
                personagem.get()
            ),
            Self::Mundo(motivo) => write!(f, "mundo da sessão: {motivo}"),
            Self::Conversa(motivo) => write!(f, "conversa da sessão: {motivo}"),
            Self::CanalRecusado(recusa) => write!(f, "canal recusado: {recusa}"),
            Self::TrocaDesativada => write!(f, "troca de canal desativada"),
            Self::TrocaRecusada(erro) => write!(f, "troca de canal recusada: {erro}"),
            Self::TrocaJaUsada => write!(f, "token de troca ja usado"),
            Self::TrocaAlvoInvalido => write!(f, "canal de destino invalido"),
            Self::Party(erro) => write!(f, "party recusada: {erro:?}"),
            Self::Troca(erro) => write!(f, "troca recusada: {erro:?}"),
            Self::Arch(erro) => write!(f, "arch recusado: {erro:?}"),
        }
    }
}

impl std::error::Error for ErroSessaoPersistida {}

impl From<StoreError> for ErroSessaoPersistida {
    fn from(erro: StoreError) -> Self {
        Self::Persistencia(erro)
    }
}

impl From<wyd_core::dominio::party::ErroDeParty> for ErroSessaoPersistida {
    fn from(erro: wyd_core::dominio::party::ErroDeParty) -> Self {
        Self::Party(erro)
    }
}

impl From<wyd_core::dominio::troca::ErroDeTroca> for ErroSessaoPersistida {
    fn from(erro: wyd_core::dominio::troca::ErroDeTroca) -> Self {
        Self::Troca(erro)
    }
}

impl From<wyd_core::dominio::arch::ErroDeArch> for ErroSessaoPersistida {
    fn from(erro: wyd_core::dominio::arch::ErroDeArch) -> Self {
        Self::Arch(erro)
    }
}

impl From<ErroTroca> for ErroSessaoPersistida {
    fn from(erro: ErroTroca) -> Self {
        Self::TrocaRecusada(erro)
    }
}
