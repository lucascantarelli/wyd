//! Interpretação pura dos comandos de GM enviados por sussurro ao alvo `gm`.
//!
//! O comando usa o prefixo `+` (referência WYD legado: sussurro para `gm` com
//! `+comando`) e não altera o comportamento normal do jogo quando a feature flag
//! de teste está desligada. A autorização (papel `moderator`/`admin` em
//! `game.account.role` + flag) fica no caso de uso; aqui só se interpreta texto.

/// Flag de processamento dos comandos de GM (desligada por padrão).
pub const FEATURE_GM_COMMANDS: &str = "gm-commands";

/// Campo aceito por `+set <campo> <valor>`.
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
    /// Resolve o nome do campo (sem diferenciar caixa).
    #[must_use]
    pub fn de_nome(nome: &str) -> Option<Self> {
        Some(match nome.to_ascii_lowercase().as_str() {
            "level" | "nivel" => Self::Level,
            "exp" | "experiencia" => Self::Exp,
            "coin" | "ouro" => Self::Coin,
            "hp" => Self::Hp,
            "mp" => Self::Mp,
            "magic" | "magia" => Self::Magic,
            "learned" => Self::Learned,
            "skillbonus" | "skill_bonus" => Self::SkillBonus,
            "scorebonus" | "score_bonus" => Self::ScoreBonus,
            "specialbonus" | "special_bonus" => Self::SpecialBonus,
            "critical" | "critico" => Self::Critical,
            "savemana" | "save_mana" => Self::SaveMana,
            "str" | "forca" => Self::Str,
            "int" | "inteligencia" => Self::Int,
            "dex" | "destreza" => Self::Dex,
            "con" | "constituicao" => Self::Con,
            "ac" | "armadura" => Self::Ac,
            "damage" | "dano" => Self::Damage,
            "attackrun" | "attack_run" => Self::AttackRun,
            "cp" | "chaos" => Self::Cp,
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
    /// Ajusta um campo do personagem.
    Set {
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
    /// Confirma que o estado já é persistido a cada comando; sem alteração.
    Save,
}

/// Falha de interpretação de um sussurro de comando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecusaGm {
    /// Texto vazio ou sem `+comando`.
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
            Self::Vazio => "GM: use +comando",
            Self::Desconhecido(_) => "GM: comando desconhecido",
            Self::UsoInvalido => "GM: uso invalido",
        }
    }
}

/// `true` quando o sussurro é endereçado ao alvo `gm` e começa com `+`.
#[must_use]
pub fn eh_sussurro_gm(alvo: &[u8], texto: &[u8]) -> bool {
    let alvo = alvo.trim_ascii();
    let alvo = alvo.strip_prefix(b"/").unwrap_or(alvo);
    alvo.eq_ignore_ascii_case(b"gm") && texto.trim_ascii().starts_with(b"+")
}

/// Interpreta o texto de um sussurro de GM (inclui o prefixo `+`).
pub fn interpretar(texto: &[u8]) -> Result<ComandoGm, RecusaGm> {
    let texto = std::str::from_utf8(texto).map_err(|_| RecusaGm::UsoInvalido)?;
    let texto = texto.trim().trim_start_matches('+').trim();
    if texto.is_empty() {
        return Err(RecusaGm::Vazio);
    }
    let mut partes = texto.split_whitespace();
    let primeiro = partes.next().unwrap_or("");
    let comando = primeiro.to_ascii_lowercase();
    match comando.as_str() {
        "teleport" | "tp" | "trn" => {
            let x = inteiro(partes.next())?;
            let y = inteiro(partes.next())?;
            if partes.next().is_some() || !(0..=32_767).contains(&x) || !(0..=32_767).contains(&y) {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Teleport {
                x: i32::try_from(x).map_err(|_| RecusaGm::UsoInvalido)?,
                y: i32::try_from(y).map_err(|_| RecusaGm::UsoInvalido)?,
            })
        }
        "goto" => {
            let alvo = partes.collect::<Vec<_>>().join(" ");
            if alvo.is_empty() || alvo.len() > 16 {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Goto { alvo })
        }
        "set" => {
            let campo =
                CampoGm::de_nome(partes.next().unwrap_or("")).ok_or(RecusaGm::UsoInvalido)?;
            let valor = inteiro(partes.next())?;
            if partes.next().is_some() || valor < 0 {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Set { campo, valor })
        }
        "item" | "give" => {
            let index = inteiro(partes.next())?;
            if !(1..=32_767).contains(&index) {
                return Err(RecusaGm::UsoInvalido);
            }
            let qty = match partes.next() {
                Some(valor) => inteiro(Some(valor))?,
                None => 1,
            };
            if partes.next().is_some() || !(1..=9999).contains(&qty) {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Item {
                index: i16::try_from(index).map_err(|_| RecusaGm::UsoInvalido)?,
                qty: i32::try_from(qty).map_err(|_| RecusaGm::UsoInvalido)?,
            })
        }
        "heal" | "curar" => {
            if partes.next().is_some() {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Heal)
        }
        "notice" | "aviso" => {
            let texto = texto[primeiro.len()..].trim();
            if texto.is_empty() {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Notice {
                texto: texto.to_owned(),
            })
        }
        "save" | "salvar" => {
            if partes.next().is_some() {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Save)
        }
        outro => Err(RecusaGm::Desconhecido(outro.to_owned())),
    }
}

fn inteiro(valor: Option<&str>) -> Result<i64, RecusaGm> {
    valor
        .and_then(|texto| texto.parse::<i64>().ok())
        .ok_or(RecusaGm::UsoInvalido)
}

#[cfg(test)]
mod testes;
