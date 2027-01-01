//! Interpretação pura dos comandos de GM enviados por sussurro ao alvo `gm`.
//!
//! O cliente 7662 transforma `/gm <comando>` em `MessageWhisper` ao alvo `gm`
//! com o restante da linha no texto (`move 2095,2050`). A autorização
//! (papel `moderator`/`admin` em `game.account.role` + flag) fica no caso de
//! uso; aqui só se interpreta texto.

/// Flag de processamento dos comandos de GM (desligada por padrão).
pub const FEATURE_GM_COMMANDS: &str = "gm-commands";

/// Campo aceito por `/gm set <campo> <valor>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampoGm {
    /// Nível.
    Level,
    /// Experiência.
    Exp,
    /// Moeda.
    Coin,
    /// HP atual.
    Hp,
    /// MP atual.
    Mp,
    /// Magia.
    Magic,
    /// Máscara de skills aprendidas.
    Learned,
    /// Pontos de skill livres.
    SkillBonus,
    /// Pontos de score livres.
    ScoreBonus,
    /// Pontos de especial livres.
    SpecialBonus,
    /// Crítico.
    Critical,
    /// Save mana.
    SaveMana,
    /// Força.
    Str,
    /// Inteligência.
    Int,
    /// Destreza.
    Dex,
    /// Constituição.
    Con,
    /// Armadura.
    Ac,
    /// Dano.
    Damage,
    /// Velocidade de corrida.
    AttackRun,
    /// Chaos points persistidos.
    Cp,
    /// Especial 1.
    Special1,
    /// Especial 2.
    Special2,
    /// Especial 3.
    Special3,
    /// Especial 4.
    Special4,
}

impl CampoGm {
    /// Resolve o nome canônico do campo (sem diferenciar caixa).
    #[must_use]
    pub fn de_nome(nome: &str) -> Option<Self> {
        Some(match nome.to_ascii_lowercase().as_str() {
            "level" => Self::Level,
            "exp" => Self::Exp,
            "coin" => Self::Coin,
            "hp" => Self::Hp,
            "mp" => Self::Mp,
            "magic" => Self::Magic,
            "learned" => Self::Learned,
            "skillbonus" => Self::SkillBonus,
            "scorebonus" => Self::ScoreBonus,
            "specialbonus" => Self::SpecialBonus,
            "critical" => Self::Critical,
            "savemana" => Self::SaveMana,
            "str" => Self::Str,
            "int" => Self::Int,
            "dex" => Self::Dex,
            "con" => Self::Con,
            "ac" => Self::Ac,
            "damage" => Self::Damage,
            "attackrun" => Self::AttackRun,
            "cp" => Self::Cp,
            "special1" => Self::Special1,
            "special2" => Self::Special2,
            "special3" => Self::Special3,
            "special4" => Self::Special4,
            _ => return None,
        })
    }
}

/// Comando de GM reconhecido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComandoGm {
    /// Teleporta o executante para `(x, y)` no mapa atual.
    Teleport {
        /// Coordenada X.
        x: i32,
        /// Coordenada Y.
        y: i32,
    },
    /// Teleporta o executante para a posição de outro personagem em cena.
    Goto {
        /// Nome do alvo.
        alvo: String,
    },
    /// Ajusta um campo do personagem executante ou de outro personagem em cena.
    Set {
        /// Nome do personagem alvo; `None` ajusta o próprio executante.
        alvo: Option<String>,
        /// Campo ajustado.
        campo: CampoGm,
        /// Valor absoluto.
        valor: i64,
    },
    /// Adiciona um item à primeira vaga livre da mochila.
    Item {
        /// Índice do item no catálogo/cliente.
        index: i16,
        /// Quantidade.
        qty: i32,
    },
    /// Restaura HP e MP atuais para o máximo.
    Heal,
    /// Envia um aviso no painel de todos os personagens em cena.
    Notice {
        /// Texto do aviso.
        texto: String,
    },
    /// Persiste imediatamente o estado do personagem executante.
    Save,
    /// Encerra a conexão de outro personagem em cena.
    Kick {
        /// Nome do alvo.
        alvo: String,
    },
    /// Silencia ou libera o chat de outro personagem em cena.
    Mute {
        /// Nome do alvo.
        alvo: String,
        /// `true` para silenciar; `false` para liberar.
        ativo: bool,
    },
    /// Alterna a cópia do chat de outro personagem para o executante.
    Snoop {
        /// Nome do alvo.
        alvo: String,
    },
    /// Teleporta todos os personagens em cena para a posição do executante.
    AllSummon,
    /// Cria um mob combatente na posição do executante.
    Create {
        /// `MobID` do template em cena.
        mob_id: u16,
    },
}

/// Falha de interpretação de um sussurro de comando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecusaGm {
    /// Texto vazio ou sem comando.
    Vazio,
    /// Comando desconhecido.
    Desconhecido(String),
    /// Argumentos ausentes ou fora da faixa.
    UsoInvalido,
}

impl RecusaGm {
    /// Texto curto para o painel do cliente.
    #[must_use]
    pub fn mensagem(&self) -> &'static str {
        match self {
            Self::Vazio => "GM: use /gm comando",
            Self::Desconhecido(_) => "GM: comando desconhecido",
            Self::UsoInvalido => "GM: uso invalido",
        }
    }
}

mod entrada;
pub use entrada::{eh_sussurro_gm, interpretar};

#[cfg(test)]
mod testes;
