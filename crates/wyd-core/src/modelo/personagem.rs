//! Resumo de personagem para a tela de seleção e a entrada em cena.
//!
//! O `wyd-db` lê as tabelas de personagem/status/scores/itens e devolve este
//! resumo; o `wyd-server` o converte para os payloads CPSock sem conhecer SQL.

use crate::modelo::id::{AccountId, CharacterId};
use crate::modelo::posicao::Ponto;

/// Item de equipamento ou mochila no resumo do personagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ItemResumo {
    /// Índice do item no cliente (`STRUCT_ITEM.sIndex`).
    pub index: i16,
    /// Quantidade persistida (`EF_AMOUNT` no fio quando maior que 1).
    pub qty: i32,
    /// Nível de refino (0–15).
    pub refine: u8,
    /// Marca de item Ancient.
    pub ancient: bool,
    /// Efeito de gema (0–4).
    pub gem_effect: u8,
    /// Valor da gema.
    pub gem_value: u8,
    /// Flags persistidas no slot (`game.character_item.flags`/`game.vault_item.flags`);
    /// metadado de persistência, não vai no fio.
    pub flags: i32,
}

impl ItemResumo {
    /// Slot vazio.
    pub const VAZIO: Self = Self {
        index: 0,
        qty: 0,
        refine: 0,
        ancient: false,
        gem_effect: 0,
        gem_value: 0,
        flags: 0,
    };
}

/// Item ocupado no baú da conta (`game.vault_item`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemBau {
    /// Slot do baú (`0`–`127`).
    pub slot: u8,
    /// Item persistido no slot.
    pub item: ItemResumo,
}

/// Conteúdo do baú da conta montado na abertura do `merchant=2` (moeda e itens
/// lidos separadamente).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BauDeConta {
    /// Moeda do baú (`game.account_wallet.coin`).
    pub coin: i64,
    /// Itens ocupados, ordenados por slot.
    pub itens: Vec<ItemBau>,
}

/// Camada de progressão persistida em `game.character.tier`.
///
/// Só `Mortal` tem as regras de nível e AC desta fatia; `Arch` e os demais tiers
/// ficam para o modelo completo e devolvem `H` sem bônus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tier {
    /// Mortal (vaga 0).
    #[default]
    Mortal,
    /// Arch (vaga 1).
    Arch,
    /// God, Subcelestial, God2, Nightmare ou valor desconhecido.
    Outro,
}

impl Tier {
    /// Converte o texto de `game.character.tier` na camada tipada.
    #[must_use]
    pub fn de_texto(texto: &str) -> Self {
        if texto.eq_ignore_ascii_case("mortal") {
            Self::Mortal
        } else if texto.eq_ignore_ascii_case("arch") {
            Self::Arch
        } else {
            Self::Outro
        }
    }
}

/// `STRUCT_SCORE` já resolvido para o personagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScoreResumo {
    /// Nível.
    pub level: i32,
    /// Armadura.
    pub ac: i32,
    /// Dano.
    pub damage: i32,
    /// Byte de mercador.
    pub merchant: u8,
    /// Velocidade de corrida.
    pub attack_run: u8,
    /// Direção.
    pub direction: u8,
    /// Taxa de caos.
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
    /// Especiais.
    pub special: [i16; 4],
}

/// Fotografia do personagem usada na seleção e na entrada em cena.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonagemResumo {
    /// Identificador do personagem.
    pub character_id: CharacterId,
    /// Conta dona.
    pub account_id: AccountId,
    /// Vaga (0–3).
    pub slot: i16,
    /// Nome em texto (o servidor codifica em CP1252 no fio).
    pub name: String,
    /// Classe do cliente.
    pub class: i16,
    /// Camada de progressão (`game.character.tier`).
    pub tier: Tier,
    /// Nível.
    pub level: i32,
    /// Experiência.
    pub exp: i64,
    /// Chaos points persistidos (`game.character_chaos.cp`, −75..75); `PKPoint = cp + 75`.
    pub cp: i16,
    /// Abates PvP consecutivos (`game.character_chaos.cur_kill`, 0..200).
    pub cur_kill: u8,
    /// Total de abates PvP (`game.character_chaos.tot_kill`, 0..32767).
    pub tot_kill: u16,
    /// Moeda do personagem.
    pub coin: i64,
    /// Magia.
    pub magic: i32,
    /// Máscara de skills aprendidas.
    pub learned_skill_mask: i64,
    /// Pontos de score livres.
    pub score_bonus: i32,
    /// Pontos de especial livres.
    pub special_bonus: i32,
    /// Pontos de skill livres.
    pub skill_bonus: i32,
    /// Crítico.
    pub critical: i16,
    /// Save mana.
    pub save_mana: i16,
    /// Ponto salvo em X.
    pub recall_x: i16,
    /// Ponto salvo em Y.
    pub recall_y: i16,
    /// Posição atual em X.
    pub pos_x: i16,
    /// Posição atual em Y.
    pub pos_y: i16,
    /// Última cidade de nascimento onde o servidor viu o personagem (`0`–`3`); `4` legado de
    /// Noatum é ignorado como spawn; `None` mantém o ponto salvo.
    pub last_city: Option<i16>,
    /// HP atual.
    pub hp: i32,
    /// MP atual.
    pub mp: i32,
    /// HP máximo.
    pub hp_max: i32,
    /// MP máximo.
    pub mp_max: i32,
    /// Regeneração de HP.
    pub regen_hp: i16,
    /// Regeneração de MP.
    pub regen_mp: i16,
    /// Resistências (fogo, gelo, trovão, magia).
    pub resist: [i16; 4],
    /// Score base.
    pub base_score: ScoreResumo,
    /// Score corrente.
    pub current_score: ScoreResumo,
    /// Especiais (`Special[4]`).
    pub special: [i16; 4],
    /// Atalhos de skill (`ShortSkill[4]`).
    pub short_skill: [u8; 4],
    /// Equipamentos (`Equip[16]`).
    pub equip: [ItemResumo; 16],
    /// Mochila (`Carry[64]`).
    pub carry: [ItemResumo; 64],
}

/// Menor ID de cidade válido (`0`, Armia).
pub const CIDADE_MIN: i16 = 0;
/// Maior ID aceito na coluna `last_city` (`4`, Noatum legado; não é ponto de nascimento).
pub const CIDADE_MAX: i16 = 4;

/// Indica se `id` está na faixa aceita pela coluna (`0..=4`).
#[must_use]
pub fn cidade_valida(id: i16) -> bool {
    (CIDADE_MIN..=CIDADE_MAX).contains(&id)
}

/// Posição inicial do mapa implícito do canal (`BaseMob.SPX/SPY` = 2096/2096;
/// `2096 >> 7 = 16`, que resolve `env\Field1616.trn`).
pub const POSICAO_INICIAL: Ponto = Ponto { x: 2096, y: 2096 };

impl PersonagemResumo {
    /// Posição inicial para a entrada em cena: posição salva, ponto de retorno ou
    /// posição inicial do mapa implícito do canal quando ambos estão zerados.
    #[must_use]
    pub fn posicao_inicial(&self) -> Ponto {
        if self.pos_x != 0 || self.pos_y != 0 {
            Ponto::novo(i32::from(self.pos_x), i32::from(self.pos_y))
        } else if self.recall_x != 0 || self.recall_y != 0 {
            Ponto::novo(i32::from(self.recall_x), i32::from(self.recall_y))
        } else {
            POSICAO_INICIAL
        }
    }

    /// Ponto de retorno: recall válido ou, se ausente, a posição inicial.
    #[must_use]
    pub fn ponto_retorno(&self) -> Ponto {
        if self.recall_x != 0 || self.recall_y != 0 {
            Ponto::novo(i32::from(self.recall_x), i32::from(self.recall_y))
        } else {
            self.posicao_inicial()
        }
    }
}

impl Default for PersonagemResumo {
    fn default() -> Self {
        Self {
            character_id: CharacterId::novo(0),
            account_id: AccountId::novo(0),
            slot: 0,
            name: String::new(),
            class: 0,
            tier: Tier::Mortal,
            level: 1,
            exp: 0,
            cp: 0,
            cur_kill: 0,
            tot_kill: 0,
            coin: 0,
            magic: 0,
            learned_skill_mask: 0,
            score_bonus: 0,
            special_bonus: 0,
            skill_bonus: 0,
            critical: 0,
            save_mana: 0,
            recall_x: 0,
            recall_y: 0,
            pos_x: 0,
            pos_y: 0,
            last_city: None,
            hp: 0,
            mp: 0,
            hp_max: 0,
            mp_max: 0,
            regen_hp: 0,
            regen_mp: 0,
            resist: [0; 4],
            base_score: ScoreResumo::default(),
            current_score: ScoreResumo::default(),
            special: [0; 4],
            short_skill: [0; 4],
            equip: [ItemResumo::VAZIO; 16],
            carry: [ItemResumo::VAZIO; 64],
        }
    }
}
