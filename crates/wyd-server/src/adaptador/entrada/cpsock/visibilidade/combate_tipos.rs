//! Tipos do pedido e do relato de ataque na cena.

use wyd_core::dominio::combate::{HabilidadeDeGolpe, RecusaDeHabilidade};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_protocol::payload::TargetDamage;

use super::vida::NyerdsSalvo;

/// Dados do pacote `Attack` que influenciam a resolução.
pub(crate) struct DadosDeAtaque {
    /// `true` quando `dam[0].Damage == -1` (skill); `false` para corpo a corpo.
    pub(crate) usar_skill: bool,
    /// Habilidade resolvida pelo catálogo no handler (quando skill).
    pub(crate) habilidade: Option<HabilidadeDeGolpe>,
    /// `Attack.Progress` enviado pelo cliente.
    pub(crate) progresso: u16,
    /// Semente do RNG MSVC por pacote (relógio/tick/sessão).
    pub(crate) semente: u32,
    /// `true` com `AttackTwo`/`Attack` (habilita o proc de Lâmina Aérea).
    pub(crate) permite_proc: bool,
    /// Membros do party do atacante para o rateio de EXP/drop (`G-04`).
    pub(crate) party: Vec<SessionId>,
}

/// Alvo com HP alterado no ataque; o handler persiste o novo valor.
pub(crate) struct AlvoAtingido {
    /// Sessão do alvo em cena.
    pub(crate) sessao: SessionId,
    /// Conta dona do alvo.
    pub(crate) conta: AccountId,
    /// Personagem alvo.
    pub(crate) personagem: CharacterId,
    /// HP posterior ao golpe.
    pub(crate) hp: i32,
}

/// Recompensa de um membro do party (além do matador) a persistir.
pub(crate) struct RecompensaDeMembro {
    /// Sessão do membro em cena.
    pub(crate) sessao: SessionId,
    /// Conta dona do membro.
    pub(crate) conta: AccountId,
    /// Personagem do membro.
    pub(crate) personagem: CharacterId,
    /// CAS de EXP/nível/ouro/drops do membro.
    pub(crate) save: CharacterRewardSave,
}

/// Vítima de morte PvP com o chaos calculado para persistir.
pub(crate) struct ChaosDeAlvo {
    /// Sessão da vítima.
    pub(crate) sessao: SessionId,
    /// Conta dona da vítima.
    pub(crate) conta: AccountId,
    /// Personagem vítima.
    pub(crate) personagem: CharacterId,
    /// `cp` anterior à recuperação, usado na penalidade de EXP do respawn.
    pub(crate) cp_penalidade: i16,
    /// CAS de chaos da vítima; `None` quando nada mudou.
    pub(crate) save: Option<CharacterRewardSave>,
}

/// Relato de um ataque aplicado na cena.
pub(crate) struct RelatoDeAtaque {
    /// Danos por alvo na ordem do pedido; alvo inválido recebe zero.
    pub(crate) danos: Vec<TargetDamage>,
    /// Alvos com HP alterado (novo valor a persistir).
    pub(crate) atingidos: Vec<AlvoAtingido>,
    /// HP atual do atacante.
    pub(crate) hp: i32,
    /// MP atual do atacante.
    pub(crate) mp: i32,
    /// `true` quando o MP do atacante mudou no ataque.
    pub(crate) mp_alterado: bool,
    /// EXP atual do atacante.
    pub(crate) exp: i64,
    /// Posição atual do atacante.
    pub(crate) posicao: Ponto,
    /// `Attack.Progress` devolvido ao cliente.
    pub(crate) progresso: u16,
    /// `DoubleCritical` do pacote (bits 0/1/2).
    pub(crate) critico_duplo: u8,
    /// Rastreador `ReqMp` do legado (MP restante após o custo da skill).
    pub(crate) req_mp: i16,
    /// Quantidade de alvos que acertaram.
    pub(crate) acertos: usize,
    /// `mob_id`s dos alvos que morreram.
    pub(crate) mortos: Vec<u16>,
    /// Alvos visíveis, porém fora do alcance.
    pub(crate) fora_de_alcance: usize,
    /// Alvos ausentes ou fora da vista do atacante.
    pub(crate) fora_da_vista: usize,
    /// Recompensa do abate a persistir (`SaveCharacterReward`), se houve mudança.
    pub(crate) recompensa: Option<CharacterRewardSave>,
    /// Recompensas dos demais membros do party no abate (`G-04`).
    pub(crate) recompensas_de_equipe: Vec<RecompensaDeMembro>,
    /// Chaos das vítimas jogadoras a persistir antes do ack de morte.
    pub(crate) chaos_vitimas: Vec<ChaosDeAlvo>,
    /// Vítimas salvas pelo Nyerds (769): carga de `Equip[13]` a persistir/anunciar.
    pub(crate) nyerds_salvos: Vec<NyerdsSalvo>,
}

/// Resultado de um pedido de ataque na cena.
pub(crate) enum ResultadoDeAtaqueNaCena {
    /// Ataque resolvido contra pelo menos um alvo; gera resposta `Attack<N>`.
    Resolvido(Box<RelatoDeAtaque>),
    /// Pedido recusado sem resposta de ataque; o motivo vai para o log.
    Recusado(&'static str),
}

pub(super) fn motivo_de_recusa(recusa: RecusaDeHabilidade) -> &'static str {
    match recusa {
        RecusaDeHabilidade::Passiva => "skill_passiva",
        RecusaDeHabilidade::ClasseErrada => "skill_classe",
        RecusaDeHabilidade::NaoAprendida => "skill_nao_aprendida",
        RecusaDeHabilidade::SemDano => "skill_sem_dano",
    }
}
