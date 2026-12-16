//! Porta de persistência de sessão/personagem do canal.
//!
//! O core define os snapshots e erros do contrato C4; o `wyd-db` implementa o SQL; o servidor
//! consome esta porta para abrir a sessão no login, selecionar personagem e liberar no fim da
//! conexão, sem conhecer driver nem tabela.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

/// Persistência de sessão e personagem usada pelo canal.
pub trait RepositorioSessao: Send + Sync {
    /// Resolve a conta ativa pelo login normalizado; ausência é `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura falha.
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError>;

    /// Abre uma sessão viva para a conta no canal e com a versão do cliente.
    ///
    /// # Errors
    ///
    /// Devolve os erros tipados do contrato C4: conta/canal ausente, sessão viva duplicada,
    /// indisponibilidade ou incerteza de commit.
    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError>;

    /// Seleciona o personagem em uma sessão viva ainda sem personagem.
    ///
    /// # Errors
    ///
    /// Devolve os erros tipados do contrato C4.
    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError>;

    /// Libera a sessão uma vez com o motivo informado.
    ///
    /// # Errors
    ///
    /// Devolve os erros tipados do contrato C4.
    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError>;

    /// Lê a sessão pelo identificador; ausência é `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura falha.
    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError>;

    /// Lê o personagem escopado à conta; outra conta ou excluído é `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura falha.
    fn carregar_personagem(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError>;

    /// Lista os personagens vivos da conta na ordem da vaga da tela de seleção.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura falha.
    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError>;
}
