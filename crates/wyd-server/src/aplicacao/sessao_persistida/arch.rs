//! Quests oficiais e criação do Arch sobre a sessão persistida.
//!
//! O caso de uso lê o estado pela porta, aplica a regra pura de `wyd-core` e
//! só então chama a transação do repositório. O payload de fio/NPC fica para a
//! captura A1 (`H`), como nas demais fatias; aqui ficam as APIs públicas.

use wyd_core::dominio::arch::{
    validar_conclusao_quest_arch, validar_criacao_arch, ConsumoDeArch, CriacaoDeArchGravada,
    EstadoDeArch, QuestArch, VAGA_ARCH,
};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::StoreError;

use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::personagem::NovoPersonagem;

impl SessoesDoCanal {
    fn contexto_arch(
        &self,
        sessao: SessionId,
    ) -> Result<(AccountId, CharacterId, EstadoDeArch), ErroSessaoPersistida> {
        let snapshot = self
            .repositorio
            .carregar_sessao(sessao)
            .map_err(ErroSessaoPersistida::Persistencia)?
            .ok_or(ErroSessaoPersistida::Persistencia(StoreError::NotFound))?;
        if !snapshot.esta_viva() {
            return Err(ErroSessaoPersistida::Persistencia(
                StoreError::VersionConflict,
            ));
        }
        let personagem = snapshot
            .character_id
            .ok_or(ErroSessaoPersistida::Persistencia(
                StoreError::VersionConflict,
            ))?;
        let estado = self
            .repositorio
            .estado_de_arch(personagem)
            .map_err(ErroSessaoPersistida::Persistencia)?
            .ok_or(ErroSessaoPersistida::Persistencia(StoreError::NotFound))?;
        Ok((snapshot.account_id, personagem, estado))
    }

    /// Lê o estado atual do Mortal para as quests oficiais e a criação do Arch.
    ///
    /// # Errors
    ///
    /// Devolve erro de persistência quando a sessão/estado não está disponível
    /// ou diverge.
    pub fn estado_de_arch(&self, sessao: SessionId) -> Result<EstadoDeArch, ErroSessaoPersistida> {
        self.contexto_arch(sessao).map(|(_, _, estado)| estado)
    }

    /// Conclui uma das duas quests oficiais do fluxo Mortal→Arch e devolve o
    /// consumo efetivado na transação.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Arch`] com a recusa da regra, ou erro de
    /// persistência quando a sessão/estado não está disponível ou diverge.
    pub fn concluir_quest_arch(
        &self,
        sessao: SessionId,
        quest: QuestArch,
    ) -> Result<Vec<ConsumoDeArch>, ErroSessaoPersistida> {
        let (conta, personagem, estado) = self.contexto_arch(sessao)?;
        validar_conclusao_quest_arch(&estado, quest)?;
        self.repositorio
            .concluir_quest_arch(sessao, conta, personagem, quest)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Cria o Arch na vaga 1 com o nome do Mortal, consumindo Pedra e Sephirot,
    /// e devolve o identificador e o consumo efetivado.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Arch`] com a recusa da regra, ou erro de
    /// persistência quando a sessão/estado não está disponível ou a transação
    /// não confirma.
    pub fn criar_arch(
        &self,
        sessao: SessionId,
    ) -> Result<CriacaoDeArchGravada, ErroSessaoPersistida> {
        let (conta, personagem, estado) = self.contexto_arch(sessao)?;
        let criacao = validar_criacao_arch(&estado)?;
        let novo = NovoPersonagem {
            slot: VAGA_ARCH,
            nome: estado.nome,
            classe: criacao.classe,
        };
        self.repositorio
            .criar_arch(sessao, conta, personagem, novo)
            .map_err(ErroSessaoPersistida::Persistencia)
    }
}
