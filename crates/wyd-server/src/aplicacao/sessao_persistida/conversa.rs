//! Integração do caso de uso de sessão com a conversa de jogo do canal.

use std::sync::Arc;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;

use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::conversa::{PresencaDeChat, ResultadoDeChat};
use crate::porta::conversa::{ConversaNoCanal, DestinoDeChat};

impl SessoesDoCanal {
    /// Injeta a entrega de conversa do processo usada pelo `MessageChat`.
    #[must_use]
    pub fn com_conversa(mut self, conversa: Arc<dyn ConversaNoCanal>) -> Self {
        self.conversa = Some(conversa);
        self
    }

    /// Registra o destino de chat de uma sessão enquanto a conexão está aberta.
    pub fn entrar_na_conversa(&self, sessao: SessionId, destino: Arc<dyn DestinoDeChat>) {
        if let Some(conversa) = &self.conversa {
            conversa.entrar(sessao, destino);
        }
    }

    /// Registra o personagem em cena na conversa do processo.
    pub fn registrar_na_conversa(&self, sessao: SessionId, presenca: PresencaDeChat) {
        if let Some(conversa) = &self.conversa {
            conversa.registrar(sessao, presenca);
        }
    }

    /// Atualiza a posição da sessão no roteamento por raio.
    pub fn atualizar_na_conversa(&self, sessao: SessionId, posicao: Ponto) {
        if let Some(conversa) = &self.conversa {
            conversa.atualizar_posicao(sessao, posicao);
        }
    }

    /// Silencia ou libera o chat de um personagem pelo nome; `false` se ausente.
    pub(crate) fn definir_mudo_global(&self, nome: &str, ativo: bool) -> bool {
        self.conversa
            .as_ref()
            .is_some_and(|conversa| conversa.definir_mudo(nome.as_bytes(), ativo))
    }

    /// Alterna o snoop do chat do alvo para a sessão do GM; `None` se o alvo falta.
    pub(crate) fn alternar_snoop(&self, sessao: SessionId, nome: &str) -> Option<bool> {
        self.conversa
            .as_ref()
            .and_then(|conversa| conversa.alternar_snoop(sessao, nome.as_bytes()))
    }

    /// Processa uma linha de `_MSG_MessageChat` da sessão em cena.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Conversa`] quando a conversa não foi injetada
    /// ou nenhum destino recebeu a linha.
    pub fn processar_chat(
        &self,
        sessao: SessionId,
        linha: &[u8],
    ) -> Result<ResultadoDeChat, ErroSessaoPersistida> {
        let conversa = self
            .conversa
            .as_ref()
            .ok_or_else(|| ErroSessaoPersistida::Conversa(String::from("conversa ausente")))?;
        conversa
            .processar(sessao, linha)
            .map_err(ErroSessaoPersistida::Conversa)
    }

    pub(super) fn tem_conversa(&self) -> bool {
        self.conversa.is_some()
    }

    pub(super) fn sair_da_conversa(&self, sessao: SessionId) {
        if let Some(conversa) = &self.conversa {
            conversa.sair(sessao);
        }
    }
}
