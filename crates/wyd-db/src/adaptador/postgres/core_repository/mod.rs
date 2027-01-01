//! Adaptador PostgreSQL do contrato C4 (`CoreRepository`).
//!
//! O core é dono da forma dos snapshots, da UoW e dos erros tipados; aqui ficam
//! o SQL de sessão/personagem, a transação, o mapeamento de constraint e a ponte
//! entre o trait síncrono e o `sqlx`. Nenhum erro de driver, linha ou SQLSTATE
//! atravessa a porta.
//!
//! A ponte síncrona usa `block_in_place` + `Handle::block_on` quando chamada de
//! um runtime multi-thread (o `wyd-server` usa `new_multi_thread`); fora de
//! runtime abre um runtime local de thread única. Runtime current-thread recebe
//! `Unavailable { retryable: false }`, porque não há worker para ceder enquanto
//! o trait bloqueia.

mod api;
mod api_skill;
mod bau;
mod commit;
mod conteudo;
mod conteudo_skill;
mod erros;
mod handoff;
mod insercao;
mod leitura;
mod mapeamento;
mod personagem;
mod ponte;
mod quest;
mod tipos;

pub use conteudo::{
    ConteudoNpcBanco, DefinicaoNpcBanco, ItemCatalogoBanco, ItemLojaBanco, SkillCatalogoBanco,
    TemplateNpcBanco,
};
pub use conteudo_skill::DadosSkillMasterBanco;
pub use personagem::{PersonagemItemNovo, PersonagemNovo};
pub use quest::EstadoQuestBanco;
pub use tipos::{AtributosDeChatBanco, CanalBanco};

use crate::pool::Pool;
use sqlx::PgPool;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, CommitReceipt, SessionSnapshot, UnitOfWork};
use wyd_core::porta::core_repository::{CoreRepository, StoreError};

/// Adaptador PostgreSQL de [`CoreRepository`].
#[derive(Debug, Clone)]
pub struct AdaptadorCore {
    pool: PgPool,
}

impl AdaptadorCore {
    /// Monta o adaptador sobre um [`Pool`] já aberto pelo chamador.
    #[must_use]
    pub fn de(pool: Pool) -> Self {
        Self {
            pool: pool.inner().clone(),
        }
    }

    /// Resolve a conta ativa pelo login normalizado para abrir a sessão de jogo.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura não puder ser feita.
    pub fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        ponte::bloquear(leitura::conta_por_login(&self.pool, login))
    }

    /// Lê a configuração e a presença do canal do grupo.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha ou a coluna obrigatória está
    /// ausente.
    pub fn canal_do_grupo(
        &self,
        group_id: i16,
        channel: i16,
    ) -> Result<Option<CanalBanco>, StoreError> {
        ponte::bloquear(leitura::canal_do_grupo(&self.pool, group_id, channel))
    }

    /// Lista os personagens vivos da conta para a seleção e a entrada em cena.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura não puder ser feita.
    pub fn listar_personagens(
        &self,
        account_id: AccountId,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        ponte::bloquear(leitura::listar_personagens(&self.pool, account_id))
    }

    /// Cria o personagem e seus satélites em uma transação e devolve a lista viva
    /// atualizada antes do `COMMIT`.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando o slot/nome colide ou a persistência/leitura falha.
    pub fn criar_personagem(
        &self,
        account_id: AccountId,
        novo: &PersonagemNovo,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        ponte::bloquear(personagem::criar(&self.pool, account_id, novo))
    }

    /// Lê o estado do Mortal para as quests e a criação do Arch.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn estado_de_arch(
        &self,
        personagem: CharacterId,
    ) -> Result<Option<wyd_core::dominio::arch::EstadoDeArch>, StoreError> {
        ponte::bloquear(commit::estado_de_arch(&self.pool, personagem))
    }

    /// Conclui uma quest oficial do Arch no personagem selecionado.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a sessão/estado diverge ou a persistência falha.
    pub fn concluir_quest_arch(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        quest: wyd_core::dominio::arch::QuestArch,
    ) -> Result<Vec<wyd_core::dominio::arch::ConsumoDeArch>, StoreError> {
        ponte::bloquear(commit::concluir_quest_arch(
            &self.pool, sessao, conta, personagem, quest,
        ))
    }

    /// Cria o Arch na vaga 1 e consome Pedra e Sephirot na mesma transação.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a sessão/estado diverge, a vaga/colisão
    /// falha ou a persistência não confirma.
    pub fn criar_arch(
        &self,
        sessao: SessionId,
        conta: AccountId,
        mortal: CharacterId,
        novo: &PersonagemNovo,
    ) -> Result<wyd_core::dominio::arch::CriacaoDeArchGravada, StoreError> {
        ponte::bloquear(commit::criar_arch(&self.pool, sessao, conta, mortal, novo))
    }

    /// Exclui por soft-delete o personagem do slot/nome, libera a sessão viva e
    /// devolve a lista viva atualizada na mesma transação.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::NotFound`] quando não existe personagem vivo com a
    /// conta, vaga e nome, ou o erro da transação/`COMMIT`.
    pub fn excluir_personagem(
        &self,
        account_id: AccountId,
        slot: i16,
        nome: &str,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        ponte::bloquear(personagem::excluir(&self.pool, account_id, slot, nome))
    }
}

impl CoreRepository for AdaptadorCore {
    fn load_session(&self, session_id: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        ponte::bloquear(leitura::load_session(&self.pool, session_id))
    }

    fn load_character(
        &self,
        character_id: CharacterId,
        account_id: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        ponte::bloquear(leitura::load_character(
            &self.pool,
            character_id,
            account_id,
        ))
    }

    fn commit(&mut self, unidade: UnitOfWork) -> Result<CommitReceipt, StoreError> {
        ponte::bloquear(commit::executar(&self.pool, unidade))
    }
}
