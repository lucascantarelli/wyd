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

mod commit;
mod erros;
mod handoff;
mod leitura;
mod mapeamento;
mod ponte;

use crate::pool::Pool;
use sqlx::PgPool;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, CommitReceipt, SessionSnapshot, UnitOfWork};
use wyd_core::porta::core_repository::{CoreRepository, StoreError};

/// Configuração administrativa do canal e sessões vivas no grupo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanalBanco {
    /// `game.server_channel.enabled`.
    pub enabled: bool,
    /// `game.server_channel.max_players`.
    pub max_players: i32,
    /// `game.server_channel.maintenance`.
    pub maintenance: bool,
    /// `game.server_channel.role` (`normal` ou `verde`).
    pub role: String,
    /// Sessões vivas do grupo/canal no momento da leitura.
    pub sessoes_vivas: i64,
}

/// Atributos de roteamento de chat lidos de `game.account`/`game.guild_member`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtributosDeChatBanco {
    /// Conta com papel `moderator` ou `admin`.
    pub staff: bool,
    /// `game.guild_member.guild_id`, se houver.
    pub guilda: Option<i64>,
}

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

    /// Lê staff e guilda do personagem escopado à conta para o chat de jogo.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn atributos_de_chat(
        &self,
        character_id: CharacterId,
        account_id: AccountId,
    ) -> Result<Option<AtributosDeChatBanco>, StoreError> {
        ponte::bloquear(leitura::atributos_de_chat(
            &self.pool,
            character_id,
            account_id,
        ))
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
