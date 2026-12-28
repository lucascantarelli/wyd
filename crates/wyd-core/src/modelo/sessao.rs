//! Contrato de sessão e personagem da §3.2 de `wyd-core-0.1.0.md` (`LCORE-04`).
//!
//! Estes tipos são a forma que o core define para a porta `CoreRepository`; o
//! `wyd-db` implementa a porta e o `wyd-server` injeta o adaptador. Nenhum tipo
//! aqui contém SQL, conexão, linha de tabela ou regra de adaptador.

use crate::modelo::bau::{CargoCoinSave, CargoItemMove};
use crate::modelo::id::{AccountId, CharacterId, SessionId};
use crate::modelo::posicao::Ponto;
use crate::modelo::quest::CharacterQuestSave;
use crate::modelo::recompensa::CharacterRewardSave;

pub use crate::modelo::comercio::CharacterTradeSave;

/// Motivo pelo qual uma sessão viva foi liberada.
///
/// O conjunto é fechado pelo contrato da sessão; o adaptador traduz cada valor
/// para a representação do seu armazenamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReleaseReason {
    /// Desconexão do cliente no canal.
    Disconnect,
    /// Varredura de sessão órfã.
    Reaper,
    /// Personagem apagado com sessão viva.
    CharacterDeleted,
    /// Ação administrativa de staff.
    Admin,
}

/// Fotografia de uma sessão lida pela porta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSnapshot {
    /// Identificador da sessão.
    pub session_id: SessionId,
    /// Conta dona da sessão.
    pub account_id: AccountId,
    /// Personagem selecionado; `None` enquanto a sessão não escolheu.
    pub character_id: Option<CharacterId>,
    /// Grupo do canal.
    pub group_id: i16,
    /// Canal dentro do grupo.
    pub channel: i16,
    /// Versão do cliente que abriu a sessão.
    pub client_version: i32,
    /// Instante de abertura em milissegundos.
    pub opened_at_ms: u64,
    /// Instante de liberação em milissegundos; `None` enquanto a sessão está viva.
    pub released_at_ms: Option<u64>,
    /// Motivo da liberação; `None` enquanto a sessão está viva.
    pub released_reason: Option<ReleaseReason>,
}

impl SessionSnapshot {
    /// `true` quando a sessão ainda não foi liberada.
    #[must_use]
    pub const fn esta_viva(&self) -> bool {
        self.released_at_ms.is_none()
    }
}

/// Fotografia de um personagem escopada à conta.
///
/// O contrato fechado traz os campos de identidade e de versão; os campos de
/// estado da primeira regra de domínio entram quando essa regra for decidida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterSnapshot {
    /// Identificador do personagem.
    pub character_id: CharacterId,
    /// Conta dona do personagem; faz parte da chave de leitura.
    pub account_id: AccountId,
    /// Instante de exclusão em milissegundos; `None` quando o personagem está vivo.
    pub deleted_at_ms: Option<u64>,
    /// Versão de conteúdo com que o personagem foi criado.
    pub content_version: i16,
}

/// Recibo do estado final observado depois de `commit`.
///
/// Construa com `From<SessionSnapshot>` para manter os campos derivados iguais
/// aos do estado final.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReceipt {
    /// Sessão afetada pela unidade de trabalho.
    pub session_id: SessionId,
    /// Personagem selecionado na sessão ao final; `None` quando não há seleção.
    pub character_id: Option<CharacterId>,
    /// Instante de liberação observado ao final; `None` quando a sessão está viva.
    pub released_at_ms: Option<u64>,
    /// Estado final observado da sessão.
    pub estado_final: SessionSnapshot,
}

impl From<SessionSnapshot> for CommitReceipt {
    fn from(estado_final: SessionSnapshot) -> Self {
        Self {
            session_id: estado_final.session_id,
            character_id: estado_final.character_id,
            released_at_ms: estado_final.released_at_ms,
            estado_final,
        }
    }
}

/// Operação de escrita que compõe uma unidade de trabalho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operacao {
    /// Cria a sessão viva com personagem nulo; o adaptador gera o identificador.
    OpenSession {
        /// Conta dona da sessão.
        account_id: AccountId,
        /// Grupo do canal.
        group_id: i16,
        /// Canal dentro do grupo.
        channel: i16,
        /// Versão do cliente que abriu a sessão.
        client_version: i32,
    },
    /// Consome o handoff e cria a sessão viva na mesma unidade de trabalho.
    ///
    /// O adaptador consome `game.channel_handoff` pelo digest antes de admitir
    /// o canal e abrir a sessão; digest já consumido é
    /// `InvariantViolation::HandoffAlreadyConsumed`. Qualquer falha desfaz o
    /// consumo e a sessão juntos.
    OpenSessionWithHandoff {
        /// Conta dona da sessão.
        account_id: AccountId,
        /// Grupo do canal.
        group_id: i16,
        /// Canal dentro do grupo.
        channel: i16,
        /// Versão do cliente que abriu a sessão.
        client_version: i32,
        /// Digest SHA-256 do token de troca de canal.
        digest: [u8; 32],
        /// Validade do token em segundos desde a época UNIX.
        expires_at: i64,
    },
    /// Seleciona o personagem em uma sessão viva ainda sem personagem.
    SelectCharacter {
        /// Sessão alvo da seleção.
        session_id: SessionId,
        /// Conta dona da sessão e do personagem.
        account_id: AccountId,
        /// Personagem escolhido.
        character_id: CharacterId,
    },
    /// Libera a sessão uma vez, com o motivo informado.
    ReleaseSession {
        /// Sessão alvo da liberação.
        session_id: SessionId,
        /// Motivo da liberação.
        reason: ReleaseReason,
    },
    /// Grava a posição eventual do personagem selecionado na sessão viva.
    SaveCharacterPosition {
        /// Sessão viva que selecionou o personagem.
        session_id: SessionId,
        /// Conta dona da sessão e do personagem.
        account_id: AccountId,
        /// Personagem selecionado.
        character_id: CharacterId,
        /// Posição atual no plano da cena.
        posicao: Ponto,
        /// Última cidade (`0`–`4`) observada na sessão; `None` preserva a coluna atual.
        last_city: Option<i16>,
    },
    /// Grava o HP atual do personagem selecionado (`game.character_status.hp`).
    SaveCharacterHp {
        /// Sessão viva que selecionou o personagem.
        session_id: SessionId,
        /// Conta dona da sessão e do personagem.
        account_id: AccountId,
        /// Personagem selecionado.
        character_id: CharacterId,
        /// HP atual (`0`–`hp_max`).
        hp: i32,
    },
    /// Grava o MP atual do personagem selecionado (`game.character_status.mp`).
    SaveCharacterMp {
        /// Sessão viva que selecionou o personagem.
        session_id: SessionId,
        /// Conta dona da sessão e do personagem.
        account_id: AccountId,
        /// Personagem selecionado.
        character_id: CharacterId,
        /// MP atual (`0`–`mp_max`).
        mp: i32,
    },
    /// Grava a moeda e um slot do inventário do personagem selecionado na sessão viva.
    SaveCharacterTrade {
        /// Sessão viva que selecionou o personagem.
        session_id: SessionId,
        /// Conta dona da sessão e do personagem.
        account_id: AccountId,
        /// Personagem selecionado.
        character_id: CharacterId,
        /// Estado esperado e resultante da moeda e do slot.
        trade: CharacterTradeSave,
    },
    /// Grava a moeda do personagem e a moeda do baú da conta na mesma transação.
    ///
    /// O adaptador trava sessão, personagem e carteira, confere o CAS dos dois
    /// saldos, atualiza `game.character` e `game.account_wallet` e incrementa
    /// `game.character.version` na mesma transação; qualquer divergência é
    /// `VersionConflict` e nada é gravado.
    SaveCargoCoin {
        /// Sessão viva que selecionou o personagem.
        session_id: SessionId,
        /// Conta dona da sessão, do personagem e do baú.
        account_id: AccountId,
        /// Personagem selecionado.
        character_id: CharacterId,
        /// Estado esperado e resultante dos dois saldos.
        save: CargoCoinSave,
    },
    /// Grava a troca de um item entre dois slots (personagem e/ou baú) na mesma transação.
    ///
    /// O adaptador trava sessão, personagem e os dois slots, confere o CAS de
    /// cada lado (incluindo `ItemResumo.flags`, metadado fora do fio), atualiza
    /// `game.character_item`/`game.vault_item` gravando `flags` e incrementa
    /// `game.character.version`; qualquer divergência é `VersionConflict` e nada
    /// é gravado.
    SaveCargoItem {
        /// Sessão viva que selecionou o personagem.
        session_id: SessionId,
        /// Conta dona da sessão, do personagem e do baú.
        account_id: AccountId,
        /// Personagem selecionado.
        character_id: CharacterId,
        /// Itens esperados/resultantes e slots de origem/destino.
        mov: CargoItemMove,
    },
    /// Grava o avanço de etapa da quest e as mudanças de item na mesma transação.
    ///
    /// O adaptador trava sessão, personagem, a linha da quest e os slots,
    /// confere o CAS de progresso e de cada item e atualiza
    /// `game.character_quest`/`game.character_item`; divergência é
    /// `VersionConflict` e nada é gravado.
    SaveCharacterQuest {
        /// Sessão viva que selecionou o personagem.
        session_id: SessionId,
        /// Conta dona da sessão e do personagem.
        account_id: AccountId,
        /// Personagem selecionado.
        character_id: CharacterId,
        /// Avanço de etapa e mudanças de item.
        save: CharacterQuestSave,
    },
    /// Grava EXP, nível, ouro e drops do personagem selecionado na mesma transação.
    ///
    /// O adaptador trava sessão, personagem e slots da mochila (`16 + slot`),
    /// confere o CAS de EXP/nível/ouro e de cada item e atualiza
    /// `game.character`/`game.character_item`; divergência é `VersionConflict`
    /// e nada é gravado.
    SaveCharacterReward {
        /// Sessão viva que selecionou o personagem.
        session_id: SessionId,
        /// Conta dona da sessão e do personagem.
        account_id: AccountId,
        /// Personagem selecionado.
        character_id: CharacterId,
        /// Recompensa esperada e resultante.
        save: CharacterRewardSave,
    },
}

/// Unidade de trabalho atômica: uma ou mais operações aplicadas na ordem recebida.
///
/// A construção garante pelo menos uma operação; o adaptador aplica todas ou
/// desfaz todas, sem expor transação, `begin` ou `rollback` ao core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitOfWork {
    operacoes: Vec<Operacao>,
}

impl UnitOfWork {
    /// Unidade de trabalho com uma operação.
    #[must_use]
    pub fn nova(operacao: Operacao) -> Self {
        Self {
            operacoes: vec![operacao],
        }
    }

    /// Acrescenta uma operação ao final da unidade de trabalho.
    #[must_use]
    pub fn acrescentar(mut self, operacao: Operacao) -> Self {
        self.operacoes.push(operacao);
        self
    }

    /// Operações na ordem em que o adaptador deve aplicá-las.
    #[must_use]
    pub fn operacoes(&self) -> &[Operacao] {
        &self.operacoes
    }
}
