//! NPCs de cidade: definições de `content`, templates `STRUCT_MOB` e IDs de cena.
//!
//! O manifesto embutido (`assets/npc/templates.tsv` + `templates.bin`) guarda os blobs de 816 B;
//! cada template de `content.npc_template` é conferido pelo SHA-256 do banco antes do preparo.
//! Os NPCs habilitados do mapa recebem IDs determinísticos fora do espaço de jogador
//! (`>= MAX_USER`), com nome de `display_name` (ou do template quando vazio) e score do
//! `CurrentScore` do template; o `merchant` do fio vem de `npc_definition`. Sem socket, banco,
//! ambiente ou relógio.

use std::fmt;

use wyd_core::modelo::posicao::Ponto;

mod dialogo;
mod loja;
mod manifesto;
mod preparo;
mod template;
#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_loja;

pub use dialogo::{texto as texto_de_aviso, Aviso};
pub use loja::{atender, AcaoDeLoja, ItemLoja, LinhaDeLoja, SLOTS_DE_LOJA, TAXA_DE_LOJA};
pub use preparo::preparar_do_mapa;
pub use template::{ItemNpc, TemplateNpc};

/// Primeiro ID de cena fora do espaço de jogadores (`MAX_USER`).
pub const MAX_USER: u16 = 1000;
/// Limite exclusivo dos IDs de cena de criaturas (`MaxMob` do OpenWYD).
pub const MAX_MOB: u16 = 25_000;
/// Mapa de Armia (`content.map_definition.map_id`), único mapa da 0.1.0.
pub const MAPA_ARMIA: i16 = 0;
/// CP neutro (`PK_NEUTRAL` = 75) usado como `ChaosRate` de NPC até a captura 7662.
pub const CHAOS_RATE_NEUTRO: u8 = 75;
/// Lado do mapa em tiles; coordenadas válidas em `0..LADO_DO_MAPA`.
const LADO_DO_MAPA: i32 = 4096;

/// Definição de NPC de `content.npc_definition`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinicaoNpc {
    /// Código do insumo (`id`).
    pub id: i32,
    /// Template em `content.npc_template`.
    pub template_name: String,
    /// Nome exibido no cliente; vazio cai para `template_name`.
    pub display_name: String,
    /// `enabled`.
    pub enabled: bool,
    /// `map_id`.
    pub mapa: i16,
    /// `pos_x`.
    pub pos_x: i16,
    /// `pos_y`.
    pub pos_y: i16,
    /// `route_type`.
    pub route_type: i16,
    /// `merchant` (autoridade de `content` para o fio).
    pub merchant: i16,
    /// `generator_index` (reservado ao gerador/respawn posterior).
    pub generator_index: Option<i32>,
}

/// Template de `content.npc_template` com o SHA-256 esperado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateNpcSha {
    /// `template_name`.
    pub template_name: String,
    /// `sha256` em hexadecimal minúsculo.
    pub sha256: String,
}

/// Conteúdo de NPCs de um mapa lido pela porta de origem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConteudoNpc {
    /// Definições de `content.npc_definition`.
    pub definicoes: Vec<DefinicaoNpc>,
    /// Templates de `content.npc_template` com os hashes do banco.
    pub templates: Vec<TemplateNpcSha>,
    /// Itens de `content.npc_shop_item` dos NPCs do mapa.
    pub linhas_de_loja: Vec<LinhaDeLoja>,
}

/// `STRUCT_SCORE` do template de NPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScoreNpc {
    /// Nível.
    pub level: i32,
    /// Armadura (`Ac`).
    pub ac: i32,
    /// Ataque (`Damage`).
    pub damage: i32,
    /// `Merchant` cru do template (o fio usa `npc_definition.merchant`).
    pub merchant: u8,
    /// Velocidade de ataque.
    pub attack_run: u8,
    /// Direção.
    pub direction: u8,
    /// `ChaosRate` cru do template (o preparo normaliza para o CP neutro).
    pub chaos_rate: u8,
    /// HP máximo.
    pub max_hp: i32,
    /// MP máximo.
    pub max_mp: i32,
    /// HP atual.
    pub hp: i32,
    /// MP atual.
    pub mp: i32,
    /// Força.
    pub strength: i16,
    /// Inteligência.
    pub intelligence: i16,
    /// Destreza.
    pub dexterity: i16,
    /// Constituição.
    pub constitution: i16,
}

/// NPC pronto para a cena e para o `CreateMob`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NpcPronto {
    /// `MobID` de cena alocado em `MAX_USER..MAX_MOB`.
    pub mob_id: u16,
    /// Código `content.npc_definition.id`.
    pub npc_id: i32,
    /// Nome no fio (CP1252 validado no preparo).
    pub nome: String,
    /// Posição no mapa.
    pub posicao: Ponto,
    /// Código `merchant` de `content.npc_definition` em `0..=255`.
    pub merchant: u8,
    /// Score do `CreateMob`, com `chaos_rate` normalizado.
    pub score: ScoreNpc,
    /// `Equip[i].sIndex` cru do template.
    pub equip: [u16; 16],
    /// Valor de `EF_GRADE0` (`100`) em `Equip[0]` (0 quando ausente).
    pub grade: u8,
    /// `template_name` de origem.
    pub template_name: String,
    /// `route_type`.
    pub route_type: i16,
    /// `generator_index`.
    pub generator_index: Option<i32>,
    /// Itens de loja de `content.npc_shop_item`, ordenados por slot (0..26).
    pub loja: Vec<ItemLoja>,
    /// `Exp` do `STRUCT_MOB` do template (recompensa ao matar).
    pub exp_reward: i64,
    /// `Coin` do `STRUCT_MOB` do template (recompensa ao matar).
    pub coin_reward: i64,
    /// `Carry[64]` do template (fila de drops).
    pub carry: [ItemNpc; 64],
}

impl NpcPronto {
    /// `true` para criatura de cena: sem loja/merchant e com EXP ou ouro no template.
    ///
    /// A regra exclui NPCs de serviço custom (`merchant != 0`) e mantém os
    /// combatentes da seed (`merchant == 0`, `exp_reward > 0 || coin_reward > 0`).
    #[must_use]
    pub const fn eh_mob_combatente(&self) -> bool {
        self.merchant == 0 && (self.exp_reward > 0 || self.coin_reward > 0)
    }
}

/// Falha tipada da carga e do preparo de NPCs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroNpc {
    /// Falha ao ler o conteúdo na fonte.
    Fonte(String),
    /// Manifesto embutido inválido.
    Manifesto(String),
    /// Template ausente em `content.npc_template` ou no manifesto.
    TemplateAusente(String),
    /// SHA-256 do banco difere do manifesto ou do blob embutido.
    HashDivergente {
        /// Nome do template.
        template: String,
        /// SHA-256 recebido do banco.
        banco: String,
        /// SHA-256 esperado (manifesto ou blob).
        esperado: String,
    },
    /// Blob do template com tamanho diferente de 816 bytes.
    TemplateInvalido(String),
    /// Nome de NPC sem representação CP1252.
    NomeInvalido {
        /// Código do NPC.
        npc_id: i32,
        /// Nome recusado.
        nome: String,
    },
    /// `merchant` fora da faixa do fio (`0..=255`).
    MerchantForaDaFaixa {
        /// Código do NPC.
        npc_id: i32,
        /// `merchant` recebido de `content`.
        merchant: i16,
    },
    /// Posição fora dos limites do mapa (`0..=4095`).
    PosicaoForaDoMapa {
        /// Código do NPC.
        npc_id: i32,
        /// `pos_x`.
        x: i16,
        /// `pos_y`.
        y: i16,
    },
    /// Acabaram os IDs de cena (`MAX_USER..MAX_MOB`).
    SemEspacoDeCena,
    /// Linha de `content.npc_shop_item` fora das faixas válidas.
    LojaInvalida {
        /// Código do NPC.
        npc_id: i32,
        /// Motivo da recusa.
        motivo: String,
    },
    /// Asset de diálogo da loja inválido.
    DialogoInvalido(String),
    /// Linha do catálogo de itens inválida no boot.
    CatalogoInvalido {
        /// `item_index` da linha.
        item_index: i32,
        /// Motivo da recusa.
        motivo: String,
    },
    /// Catálogo de habilidades inválido no boot.
    HabilidadesInvalidas(String),
}

impl fmt::Display for ErroNpc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fonte(motivo) => write!(f, "falha ao ler o conteúdo de NPCs: {motivo}"),
            Self::Manifesto(motivo) => write!(f, "manifesto de templates inválido: {motivo}"),
            Self::TemplateAusente(nome) => write!(f, "template de NPC ausente: {nome}"),
            Self::HashDivergente {
                template,
                banco,
                esperado,
            } => write!(
                f,
                "SHA-256 divergente para {template}: banco={banco}, esperado={esperado}"
            ),
            Self::TemplateInvalido(motivo) => write!(f, "template de NPC inválido: {motivo}"),
            Self::NomeInvalido { npc_id, nome } => {
                write!(f, "nome do NPC {npc_id} fora do CP1252: {nome:?}")
            }
            Self::MerchantForaDaFaixa { npc_id, merchant } => {
                write!(f, "NPC {npc_id} com merchant fora de 0..=255: {merchant}")
            }
            Self::PosicaoForaDoMapa { npc_id, x, y } => {
                write!(f, "NPC {npc_id} fora do mapa em ({x}, {y})")
            }
            Self::SemEspacoDeCena => write!(f, "sem ID de cena livre para NPCs"),
            Self::LojaInvalida { npc_id, motivo } => {
                write!(f, "loja do NPC {npc_id} inválida: {motivo}")
            }
            Self::DialogoInvalido(motivo) => {
                write!(f, "diálogo da loja inválido: {motivo}")
            }
            Self::CatalogoInvalido { item_index, motivo } => {
                write!(f, "catálogo de itens inválido em {item_index}: {motivo}")
            }
            Self::HabilidadesInvalidas(motivo) => {
                write!(f, "catálogo de habilidades inválido: {motivo}")
            }
        }
    }
}

impl std::error::Error for ErroNpc {}
