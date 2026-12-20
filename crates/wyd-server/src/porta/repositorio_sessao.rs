//! Porta de persistência de sessão/personagem do canal.
//!
//! O core define os snapshots e erros do contrato C4; o `wyd-db` implementa o SQL; o servidor
//! consome esta porta para abrir a sessão no login, selecionar personagem e liberar no fim da
//! conexão, sem conhecer driver nem tabela.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

use crate::dominio::canal_regras::{ConfiguracaoDoCanal, EstadoDoCanal, PapelDoCanal};
use crate::dominio::conversa::AtributosDeChat;
use crate::dominio::personagem::NovoPersonagem;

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

    /// Lê a configuração e a presença do canal no grupo.
    ///
    /// Dublês de teste herdam um canal normal disponível; adaptadores reais
    /// sobrescrevem com `game.server_channel`.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha ou a linha é inválida.
    fn estado_do_canal(
        &self,
        _grupo: i16,
        _canal: i16,
    ) -> Result<Option<EstadoDoCanal>, StoreError> {
        Ok(Some(EstadoDoCanal {
            configuracao: ConfiguracaoDoCanal {
                enabled: true,
                max_players: i32::MAX,
                maintenance: false,
                papel: PapelDoCanal::Normal,
            },
            sessoes_vivas: 0,
        }))
    }

    /// Lista os personagens vivos da conta na ordem da vaga da tela de seleção.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::Unavailable`] quando a leitura falha.
    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError>;

    /// Cria o personagem validado e devolve a lista viva atualizada na mesma
    /// transação do repositório.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando o slot/nome já existe ou a persistência/leitura falha;
    /// falha na leitura desfaz a escrita.
    fn criar_personagem(
        &self,
        _conta: AccountId,
        _novo: NovoPersonagem,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }

    /// Marca o personagem do slot/nome como excluído, libera a sessão viva e
    /// devolve a lista viva atualizada na mesma transação.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError::NotFound`] quando não existe personagem vivo com a
    /// conta, vaga e nome, ou o erro da transação.
    fn excluir_personagem(
        &self,
        _conta: AccountId,
        _slot: i16,
        _nome: &str,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }

    /// Abre a sessão consumindo o handoff de troca de canal na mesma transação.
    ///
    /// Digest já consumido devolve
    /// `StoreError::InvariantViolation(InvariantViolation::HandoffAlreadyConsumed)`;
    /// qualquer falha de abertura desfaz o consumo e a sessão juntos. Dublês sem
    /// troca herdam a abertura comum; adaptadores reais consomem
    /// `game.channel_handoff` antes de admitir o canal.
    ///
    /// # Errors
    ///
    /// Devolve os erros tipados do contrato C4.
    fn abrir_sessao_com_troca(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
        _digest: [u8; 32],
        _expira_em: i64,
    ) -> Result<SessionSnapshot, StoreError> {
        self.abrir_sessao(conta, grupo, canal, versao_cliente)
    }

    /// Lê guilda e papel de staff do personagem para o roteamento de chat.
    ///
    /// Dublês herdam os atributos padrão (sem party, guilda ou staff).
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    fn atributos_de_chat(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<AtributosDeChat, StoreError> {
        Ok(AtributosDeChat::padrao())
    }
}
