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

mod bau;
mod commit;
mod conteudo;
mod erros;
mod handoff;
mod leitura;
mod mapeamento;
mod personagem;
mod ponte;
mod quest;

pub use conteudo::{
    ConteudoNpcBanco, DefinicaoNpcBanco, ItemCatalogoBanco, ItemLojaBanco, TemplateNpcBanco,
};
pub use personagem::{PersonagemItemNovo, PersonagemNovo};
pub use quest::EstadoQuestBanco;

use self::erros::map_erro_sql;
use crate::adaptador::postgres::pin as pin_sql;
use crate::adaptador::postgres::ResultadoPinBanco;
use crate::pool::Pool;
use sqlx::PgPool;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{BauDeConta, ItemBau, PersonagemResumo};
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

    /// Lê as definições habilitadas do mapa, os hashes dos templates e os itens de loja.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha ou uma coluna obrigatória está ausente.
    pub fn npcs_do_mapa(&self, map_id: i16) -> Result<ConteudoNpcBanco, StoreError> {
        ponte::bloquear(conteudo::npcs_do_mapa(&self.pool, map_id))
    }

    /// Lê o catálogo de itens e o override global de preço para o comércio de NPC.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn catalogo_de_loja(&self) -> Result<Vec<ItemCatalogoBanco>, StoreError> {
        ponte::bloquear(conteudo::catalogo_de_loja(&self.pool))
    }

    /// Lê a moeda da conta e os itens do baú (`merchant=2`) na mesma consulta.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn bau_da_conta(&self, account_id: AccountId) -> Result<BauDeConta, StoreError> {
        ponte::bloquear(bau::bau_da_conta(&self.pool, account_id))
    }

    /// Lê só a moeda do baú da conta (`0` quando falta carteira), sem consultar itens.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn moeda_do_bau(&self, account_id: AccountId) -> Result<i64, StoreError> {
        ponte::bloquear(bau::moeda_do_bau(&self.pool, account_id))
    }

    /// Lê só o item de um slot do baú da conta, sem consultar moeda nem outros slots.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn item_do_bau(
        &self,
        account_id: AccountId,
        slot: u8,
    ) -> Result<Option<ItemBau>, StoreError> {
        ponte::bloquear(bau::item_do_bau(&self.pool, account_id, slot))
    }

    /// Lê o tier e o progresso da quest do Campo de Treinamento.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha ou o personagem não existe.
    pub fn estado_da_quest(
        &self,
        character_id: CharacterId,
    ) -> Result<Option<EstadoQuestBanco>, StoreError> {
        ponte::bloquear(quest::estado_da_quest(&self.pool, character_id))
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

    /// Informa se a conta ativa tem PIN no PostgreSQL; conta ausente é `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn pin_configurado(&self, login: &str) -> Result<Option<bool>, StoreError> {
        ponte::bloquear(async {
            pin_sql::configurado(&self.pool, login)
                .await
                .map_err(|erro| map_erro_sql(&erro))
        })
    }

    /// Confere ou cadastra o PIN na transação da conta, com falhas e bloqueio persistidos.
    ///
    /// `candidatos` são os PINs já normalizados; o último é usado como PIN novo somente no primeiro
    /// cadastro, onde o banco gera o hash Argon2id se `pin_hash` ainda for nulo. `max_falhas` e
    /// `bloqueio_segundos` vêm da política do chamador. O detalhe de auditoria nunca recebe o PIN
    /// nem o hash.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a transação ou a auditoria falha.
    pub fn conferir_pin(
        &self,
        login: &str,
        candidatos: &[String],
        max_falhas: i16,
        bloqueio_segundos: i64,
    ) -> Result<ResultadoPinBanco, StoreError> {
        ponte::bloquear(async {
            pin_sql::conferir(&self.pool, login, candidatos, max_falhas, bloqueio_segundos)
                .await
                .map_err(|erro| map_erro_sql(&erro))
        })
    }

    /// Grava o PIN novo e zera falhas/bloqueio, auditando a troca.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a transação ou a auditoria falha.
    pub fn alterar_pin(
        &self,
        login: &str,
        novo_hash: &str,
    ) -> Result<ResultadoPinBanco, StoreError> {
        ponte::bloquear(async {
            pin_sql::alterar(&self.pool, login, novo_hash)
                .await
                .map_err(|erro| map_erro_sql(&erro))
        })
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
