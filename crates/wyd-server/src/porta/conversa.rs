//! Porta de entrega da conversa de jogo do canal (`G-05`).
//!
//! A conversa é fire-and-forget (`RNF-CHT-001`): não há persistência nem
//! conhecimento de socket na aplicação. O adaptador CPSock registra um destino
//! e os atributos de roteamento por sessão, aplica as regras puras do domínio
//! e entrega o quadro ao cliente.

use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;

use crate::dominio::conversa::{PresencaDeChat, ResultadoDeChat};

/// Destino de uma sessão conectada que recebe linhas de chat.
pub trait DestinoDeChat: Send + Sync {
    /// Entrega o texto já filtrado ao cliente desta sessão.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de falha quando o quadro não pode ser escrito.
    fn entregar(&self, texto: &[u8]) -> Result<(), String>;

    /// Entrega com um limite de espera para a escrita do quadro.
    ///
    /// A implementação padrão ignora o limite; o adaptador CPSock usa o limite
    /// para não prender a thread do remetente em um destino que não lê.
    fn entregar_com_limite(&self, texto: &[u8], _limite: Duration) -> Result<(), String> {
        self.entregar(texto)
    }
}

/// Entrega e roteamento da conversa do processo entre as sessões conectadas.
pub trait ConversaNoCanal: Send + Sync {
    /// Registra o destino de uma sessão conectada.
    fn entrar(&self, sessao: SessionId, destino: Arc<dyn DestinoDeChat>);

    /// Remove destino e estado de chat de uma sessão que saiu.
    fn sair(&self, sessao: SessionId);

    /// Registra o personagem em cena e seus atributos de roteamento.
    fn registrar(&self, sessao: SessionId, presenca: PresencaDeChat);

    /// Atualiza a posição usada no alcance do canal local e do grito.
    fn atualizar_posicao(&self, sessao: SessionId, posicao: Ponto);

    /// Atualiza o vínculo de party da sessão para o canal de chat (`G-04`/`G-05`).
    fn atualizar_party(&self, _sessao: SessionId, _party: Option<u64>) {}

    /// Silencia (`true`) ou libera (`false`) o chat de um personagem pelo nome.
    ///
    /// Devolve `false` quando o personagem não está conectado.
    fn definir_mudo(&self, _nome: &[u8], _ativo: bool) -> bool {
        false
    }

    /// Alterna a cópia do chat de um personagem pelo nome para a sessão do GM.
    ///
    /// Devolve `None` quando o alvo não está conectado; `Some(true)` liga e `Some(false)` desliga.
    fn alternar_snoop(&self, _sessao: SessionId, _nome: &[u8]) -> Option<bool> {
        None
    }

    /// Processa uma linha recebida do cliente sem nunca logar o texto.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de falha quando há destinos elegíveis e nenhum
    /// recebeu a linha.
    fn processar(&self, sessao: SessionId, linha: &[u8]) -> Result<ResultadoDeChat, String>;
}
