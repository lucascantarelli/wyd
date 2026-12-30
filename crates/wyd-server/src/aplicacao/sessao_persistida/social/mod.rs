//! Caso de uso de party (`G-04`) e troca entre jogadores (`G-06`) sobre a
//! sessão persistida. O estado de ambos é de sessão; a troca confirmada é
//! efetivada pela porta atômica do repositório, sem payload de fio até a
//! captura A1.

use wyd_core::modelo::id::SessionId;

use super::SessoesDoCanal;

impl SessoesDoCanal {
    pub(super) fn agora_ms(&self) -> u64 {
        if let Some(relogio) = &self.relogio {
            return relogio.agora_milissegundos();
        }
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duracao| u64::try_from(duracao.as_millis()).unwrap_or(u64::MAX))
            .unwrap_or(0)
    }

    pub(super) fn atualizar_party_no_chat(&self, sessao: SessionId, party: Option<u64>) {
        if let Some(conversa) = &self.conversa {
            conversa.atualizar_party(sessao, party);
        }
    }

    /// Remove o estado visível da sessão e atualiza o chat dos membros que ficaram.
    pub(super) fn notificar_saida_do_party(
        &self,
        sessao: SessionId,
        membros_antes: Vec<SessionId>,
        grupo: Option<u64>,
    ) {
        self.esquecer_estado_de_party(sessao);
        self.atualizar_party_no_chat(sessao, None);
        let Some(grupo) = grupo else {
            return;
        };
        for membro in membros_antes {
            if membro != sessao {
                self.atualizar_party_no_chat(membro, Some(grupo));
            }
        }
    }

    /// Remove party e troca da sessão que desconectou e atualiza o chat.
    pub(super) fn desconectar_social(&self, sessao: SessionId) {
        let mut party = self
            .party
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let membros_antes = party.membros_de(sessao);
        let grupo = party.grupo_de(sessao);
        party.desconectar(sessao);
        drop(party);
        self.notificar_saida_do_party(sessao, membros_antes, grupo);
        self.trocas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .desconectar(sessao);
    }
}

mod party;
mod party_visibilidade;
mod troca;
pub use troca::ResultadoDaTroca;
