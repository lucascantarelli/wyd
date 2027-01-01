//! Regras puras da conversa de jogo recebida por `_MSG_MessageChat` (`G-05`).
//!
//! O payload `MessageChat` tem 128 B de texto e não carrega campo de canal: os
//! canais são comandos no início da linha (`/g`, `/p`, `/gu`, `/w`, `/s`,
//! `/gm`), além do local padrão. Alcance, mute local, filtro e permissão de
//! staff são decididos aqui; o adaptador só registra participantes e entrega.

use std::fmt;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;

mod alcance;
mod filtro;
mod linha;
pub use alcance::selecionar_destinatarios;
pub use filtro::filtrar;
pub use linha::classificar;

/// Raio do canal local em unidades da cena (`H`: aguarda captura F-chat).
pub const RAIO_LOCAL: i64 = 18;
/// Raio do grito em unidades da cena (`H`: aguarda captura F-chat).
pub const RAIO_GRITO: i64 = 36;

/// Canal de conversa escolhido pelo remetente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanalDeChat {
    /// Local padrão, por raio de cena.
    Local,
    /// Todos os participantes do processo/canal.
    Global,
    /// Membros da mesma party.
    Party,
    /// Membros da mesma guilda.
    Guilda,
    /// Só o destinatário nomeado.
    Sussurro,
    /// Grito com raio ampliado.
    Grito,
    /// Equipe (staff), incluindo o remetente.
    Gm,
}

impl CanalDeChat {
    /// Rótulo estável para log.
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Global => "global",
            Self::Party => "party",
            Self::Guilda => "guilda",
            Self::Sussurro => "sussurro",
            Self::Grito => "grito",
            Self::Gm => "gm",
        }
    }
}

/// Comando de chat que altera o estado da sessão, sem publicar mensagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComandoDeChat<'a> {
    /// Silencia o autor no canal local para a sessão que executou o comando.
    Mute(&'a [u8]),
    /// Remove o silêncio local de um autor.
    Unmute(&'a [u8]),
    /// Liga ou desliga o filtro de termos para a sessão.
    Filtro(bool),
}

/// Resultado de classificar a linha recebida do cliente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MensagemDeChat<'a> {
    /// Mensagem pronta para roteamento.
    Canal {
        /// Canal escolhido.
        canal: CanalDeChat,
        /// Nome do par no sussurro.
        alvo: Option<&'a [u8]>,
        /// Corpo da mensagem já sem o comando e trim de bordas.
        texto: &'a [u8],
    },
    /// Comando de mute/filtro desta sessão.
    Comando(ComandoDeChat<'a>),
    /// Linha vazia ou só espaços.
    Vazia,
    /// Comando desconhecido, como `/cp`; ignorado sem resposta.
    Ignorada,
    /// Linha de canal conhecido com uso inválido.
    Recusada(RecusaDeChat),
}

/// Motivo de recusa de uma linha de chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecusaDeChat {
    /// Comando de canal vazio.
    TextoVazio,
    /// Sintaxe ou argumento inválido.
    UsoInvalido,
    /// Sussurro para jogador que não está em cena.
    DestinoAusente,
    /// Remetente sem party.
    SemParty,
    /// Remetente sem guilda.
    SemGuilda,
    /// Jogador comum tentando `/gm`.
    SemPermissao,
    /// Autor silenciado por comando de GM.
    Silenciado,
}

impl RecusaDeChat {
    /// Rótulo curto para log.
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::TextoVazio => "texto_vazio",
            Self::UsoInvalido => "uso_invalido",
            Self::DestinoAusente => "destino_ausente",
            Self::SemParty => "sem_party",
            Self::SemGuilda => "sem_guilda",
            Self::SemPermissao => "sem_permissao",
            Self::Silenciado => "silenciado",
        }
    }

    /// Texto curto em CP1252 para `MessagePanel`.
    #[must_use]
    pub fn mensagem(self) -> &'static str {
        match self {
            Self::TextoVazio => "Mensagem de chat vazia",
            Self::UsoInvalido => "Uso invalido do comando de chat",
            Self::DestinoAusente => "Jogador nao encontrado no canal",
            Self::SemParty => "Voce nao esta em uma party",
            Self::SemGuilda => "Voce nao esta em uma guilda",
            Self::SemPermissao => "Apenas a equipe pode usar /gm",
            Self::Silenciado => "Voce esta silenciado",
        }
    }
}

impl fmt::Display for RecusaDeChat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mensagem())
    }
}

/// Motivo de linha ignorada sem resposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoIgnorado {
    /// Linha vazia ou só espaços.
    Vazio,
    /// Comando de outra família (ex.: `/cp`).
    Comando,
}

impl MotivoIgnorado {
    /// Rótulo estável para log.
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::Vazio => "vazio",
            Self::Comando => "comando",
        }
    }
}

/// Atributos de roteamento de conversa lidos da porta de sessão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AtributosDeChat {
    /// Party atual do personagem; ausente até o subsistema de party existir.
    pub party: Option<u64>,
    /// Guilda atual do personagem (`game.guild_member`).
    pub guilda: Option<u64>,
    /// Conta com papel `moderator`/`admin`.
    pub staff: bool,
}

impl AtributosDeChat {
    /// Sem party, sem guilda e sem papel de staff.
    #[must_use]
    pub fn padrao() -> Self {
        Self::default()
    }
}

/// Presença do personagem em cena usada para rotear o chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresencaDeChat {
    /// Nome do personagem em CP1252, sem padding.
    pub nome: Vec<u8>,
    /// Posição atual na cena.
    pub posicao: Ponto,
    /// Party atual.
    pub party: Option<u64>,
    /// Guilda atual.
    pub guilda: Option<u64>,
    /// Papel de staff.
    pub staff: bool,
}

/// Participante considerado no roteamento de uma mensagem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipanteDeChat {
    /// Sessão do participante.
    pub sessao: SessionId,
    /// Nome do personagem em CP1252.
    pub nome: Vec<u8>,
    /// Posição na cena.
    pub posicao: Ponto,
    /// Party atual.
    pub party: Option<u64>,
    /// Guilda atual.
    pub guilda: Option<u64>,
    /// Papel de staff.
    pub staff: bool,
    /// Filtro de termos ativo para a sessão.
    pub filtro_ativo: bool,
    /// Nomes silenciados no canal local por esta sessão.
    pub mudos: Vec<Vec<u8>>,
}

/// Resultado do processamento de uma linha de chat no adaptador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoDeChat {
    /// Linha entregue (ou elegível sem destinatários).
    Entregue {
        /// Canal usado.
        canal: CanalDeChat,
        /// Quantos destinos receberam.
        destinatarios: usize,
        /// Tamanho do texto em bytes.
        bytes: usize,
    },
    /// Linha vazia ou comando de outra família, sem resposta.
    Ignorado(MotivoIgnorado),
    /// Linha recusada com `MessagePanel`.
    Recusado(RecusaDeChat),
    /// Comando de mute/filtro aceito com `MessagePanel`.
    Aviso(&'static str),
}

fn minusculo_cp1252(byte: u8) -> u8 {
    if (0xC0..=0xDE).contains(&byte) && byte != 0xD7 {
        return byte + 0x20;
    }
    match byte {
        0x8A => 0x9A,
        0x8C => 0x9C,
        0x8E => 0x9E,
        0x9F => 0xFF,
        outro => outro.to_ascii_lowercase(),
    }
}

/// Chave canônica de nome para mute (minúsculo CP1252/ASCII).
#[must_use]
pub fn nome_chave(nome: &[u8]) -> Vec<u8> {
    nome.iter().map(|byte| minusculo_cp1252(*byte)).collect()
}

/// Compara nomes em CP1252 sem distinguir caixa ASCII ou acentuada.
#[must_use]
pub fn nome_igual(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| minusculo_cp1252(*x) == minusculo_cp1252(*y))
}

#[cfg(test)]
mod testes;
