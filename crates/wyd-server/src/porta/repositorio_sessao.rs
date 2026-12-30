//! Porta de persistência de sessão/personagem do canal.
//!
//! O core define os snapshots e erros do contrato C4; o `wyd-db` implementa o SQL; o servidor
//! consome esta porta para abrir a sessão no login, selecionar personagem e liberar no fim da
//! conexão, sem conhecer driver nem tabela.

use wyd_core::dominio::arch::{ConsumoDeArch, CriacaoDeArchGravada, EstadoDeArch, QuestArch};
use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{BauDeConta, ItemBau, PersonagemResumo};
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

use super::bau::{MoedaDoBau, MovimentoDoBau};
use super::quest::AlteracaoDeQuest;
use crate::dominio::canal_regras::{ConfiguracaoDoCanal, EstadoDoCanal, PapelDoCanal};
use crate::dominio::conversa::AtributosDeChat;
use crate::dominio::personagem::NovoPersonagem;
use crate::dominio::quest::EstadoDaQuest;

pub use super::troca::TrocaDePersonagem;

/// Persistência de sessão e personagem usada pelo canal.
pub trait RepositorioSessao: Send + Sync {
    /// Resolve a conta ativa pelo login normalizado; ausência é `Ok(None)`.
    ///
    /// # Errors
    /// Devolve [`StoreError::Unavailable`] quando a leitura falha.
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError>;

    /// Abre uma sessão viva para a conta no canal e com a versão do cliente.
    ///
    /// # Errors
    /// Devolve os erros tipados do contrato C4.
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
    /// Devolve os erros tipados do contrato C4.
    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError>;

    /// Lê a sessão pelo identificador; ausência é `Ok(None)`.
    ///
    /// # Errors
    /// Devolve [`StoreError::Unavailable`] quando a leitura falha.
    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError>;

    /// Lê o personagem escopado à conta; outra conta ou excluído é `Ok(None)`.
    ///
    /// # Errors
    /// Devolve [`StoreError`] quando a leitura falha.
    fn carregar_personagem(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError>;

    /// Lê a configuração e a presença do canal no grupo.
    ///
    /// Dublês herdam canal normal disponível; o adaptador real lê `game.server_channel`.
    ///
    /// # Errors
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
    /// Devolve [`StoreError::Unavailable`] quando a leitura falha.
    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError>;

    /// Lê moeda e itens do baú juntos; falha de leitura vira [`StoreError`].
    fn carregar_bau(&self, _conta: AccountId) -> Result<BauDeConta, StoreError> {
        Ok(BauDeConta::default())
    }
    /// Lê só o item de um slot do baú; falha de leitura vira [`StoreError`].
    fn carregar_item_do_bau(
        &self,
        _conta: AccountId,
        _slot: u8,
    ) -> Result<Option<ItemBau>, StoreError> {
        Ok(None)
    }
    /// Lê só a moeda do baú (`0` quando falta carteira), sem consultar itens.
    ///
    /// # Errors
    /// Devolve [`StoreError`] quando a leitura falha.
    fn carregar_moeda_do_bau(&self, _conta: AccountId) -> Result<i64, StoreError> {
        Ok(0)
    }
    /// Cria o personagem validado e devolve a lista viva atualizada na mesma transação.
    ///
    /// # Errors
    /// Devolve [`StoreError`] quando o slot/nome já existe ou a persistência/leitura falha.
    fn criar_personagem(
        &self,
        _conta: AccountId,
        _novo: NovoPersonagem,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Lê o estado do Mortal para as quests oficiais e a criação do Arch.
    ///
    /// Dublês sem o fluxo herdam `None`; o adaptador lê `game.character` e satélites.
    ///
    /// # Errors
    /// Devolve [`StoreError`] quando a leitura falha.
    fn estado_de_arch(&self, _personagem: CharacterId) -> Result<Option<EstadoDeArch>, StoreError> {
        Ok(None)
    }
    /// Conclui uma quest oficial do Arch no personagem selecionado e devolve o
    /// consumo efetivado na transação.
    ///
    /// # Errors
    /// Devolve [`StoreError`] quando a sessão ou o estado diverge ou a persistência falha.
    fn concluir_quest_arch(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _quest: QuestArch,
    ) -> Result<Vec<ConsumoDeArch>, StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Cria o Arch na vaga 1 e consome Pedra e Sephirot na mesma transação,
    /// devolvendo o identificador e o consumo efetivado.
    ///
    /// # Errors
    /// Devolve [`StoreError`] quando a sessão/estado diverge ou a vaga/colisão falha.
    fn criar_arch(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _mortal: CharacterId,
        _novo: NovoPersonagem,
    ) -> Result<CriacaoDeArchGravada, StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Marca o personagem do slot/nome como excluído, libera a sessão viva e
    /// devolve a lista viva atualizada na mesma transação.
    ///
    /// # Errors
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
    /// Devolve [`StoreError`] quando a leitura falha.
    fn atributos_de_chat(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<AtributosDeChat, StoreError> {
        Ok(AtributosDeChat::padrao())
    }
    /// Executa a troca atômica de itens e ouro entre dois jogadores (`G-06`); dublês recusam.
    fn aplicar_troca_entre_jogadores(
        &self,
        _troca: wyd_core::modelo::troca::TrocaEntrePersonagens,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Grava a troca de moeda e item do comércio de NPC em uma única transação.
    fn aplicar_comercio(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _troca: TrocaDePersonagem,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Grava a troca de moeda entre personagem e baú em uma única transação.
    fn aplicar_moeda_do_bau(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _moeda: MoedaDoBau,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Grava a troca de um item entre dois slots (inclusive o baú) em uma única transação.
    fn aplicar_item_do_bau(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _movimento: MovimentoDoBau,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Lê o progresso e o tier do personagem para a quest do Campo de Treinamento.
    fn estado_da_quest(&self, _personagem: CharacterId) -> Result<EstadoDaQuest, StoreError> {
        Ok(EstadoDaQuest::default())
    }
    /// Grava o avanço de etapa e as mudanças de item da quest em uma única transação.
    fn aplicar_quest(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _alteracao: AlteracaoDeQuest,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Grava o HP do personagem selecionado na sessão viva (`SaveCharacterHp`).
    fn salvar_hp(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _hp: i32,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Grava o MP do personagem selecionado na sessão viva (`SaveCharacterMp`).
    fn salvar_mp(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _mp: i32,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Grava EXP, nível, ouro e drops do personagem selecionado (`SaveCharacterReward`).
    fn salvar_recompensa(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _save: CharacterRewardSave,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
    /// Aplica um ajuste de GM (ferramenta de teste) em uma única transação.
    fn aplicar_gm(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _ajuste: GmAjuste,
    ) -> Result<(), StoreError> {
        Err(StoreError::InvariantViolation(InvariantViolation::Other))
    }
}
