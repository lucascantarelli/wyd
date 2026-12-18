//! Regras puras do controle administrativo: comandos, token e papel.

use serde_json::Value;

/// Maior corpo JSON aceito pelo controle.
pub const MAX_CORPO: usize = 8 * 1024;
/// Tamanho máximo da mensagem de broadcast, em caracteres (contrato do admin).
pub const MENSAGEM_MAX: usize = 200;
/// Menor grupo aceito no escopo de canal (`game.server_channel`).
pub const GRUPO_MIN: i16 = 0;
/// Maior grupo aceito no escopo de canal (`game.server_channel`).
pub const GRUPO_MAX: i16 = 9;
/// Menor canal jogável aceito no escopo (`game.server_channel`).
pub const CANAL_MIN: i16 = 1;
/// Maior canal jogável aceito no escopo (`game.server_channel`).
pub const CANAL_MAX: i16 = 10;

/// Escopo de entrega de um broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscopoBroadcast {
    /// Todos os jogadores conectados ao processo.
    Todos,
    /// Somente quando o processo é o canal informado.
    Canal {
        /// Grupo da instalação.
        grupo: i16,
        /// Canal jogável.
        canal: i16,
    },
}

impl EscopoBroadcast {
    /// Confere as faixas do contrato de canal.
    #[must_use]
    pub fn valido(self) -> bool {
        match self {
            Self::Todos => true,
            Self::Canal { grupo, canal } => {
                (GRUPO_MIN..=GRUPO_MAX).contains(&grupo) && (CANAL_MIN..=CANAL_MAX).contains(&canal)
            }
        }
    }

    /// `true` quando o escopo alcança o processo do grupo/canal informado.
    #[must_use]
    pub fn alcanca(self, grupo: i16, canal: i16) -> bool {
        match self {
            Self::Todos => true,
            Self::Canal {
                grupo: alvo_grupo,
                canal: alvo_canal,
            } => alvo_grupo == grupo && alvo_canal == canal,
        }
    }
}

/// Comando aceito e ainda não aplicado ao canal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comando {
    /// Encerrar uma sessão.
    Kick {
        /// Sessão alvo.
        session_id: u64,
    },
    /// Publicar mensagem em um escopo.
    Broadcast {
        /// Texto da mensagem.
        message: String,
        /// Escopo já validado e tipado.
        escopo: EscopoBroadcast,
    },
}

/// Motivo tipado de recusa do corpo de controle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroComando {
    /// Campo obrigatório ausente no JSON.
    CampoAusente,
    /// Ação diferente de `kick` e `broadcast`.
    AcaoDesconhecida,
    /// `session_id` ausente, não numérico ou zero.
    SessaoInvalida,
    /// `message` de broadcast vazia.
    MensagemVazia,
    /// `message` acima do limite do contrato.
    MensagemLonga,
    /// `scope` fora das formas aceitas ou com coordenadas inválidas.
    EscopoInvalido,
    /// JSON malformado ou corpo que não é objeto.
    CorpoInvalido,
}

/// Registro de auditoria em memória do processo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auditoria {
    /// Ação aceita.
    pub acao: String,
    /// Trace do chamador, quando presente.
    pub trace: Option<String>,
    /// Destinos entregues (sempre 1 neste processo).
    pub delivered_to: u32,
}

impl Comando {
    /// Interpreta o corpo JSON do controle, incluindo o `scope` objeto do `wyd-admin`.
    ///
    /// # Errors
    ///
    /// [`ErroComando`] quando o JSON é inválido, falta campo, a ação é desconhecida, a sessão
    /// é inválida, a mensagem ou o escopo violam o contrato.
    pub fn de_json(corpo: &str) -> Result<Self, ErroComando> {
        let valor: Value = serde_json::from_str(corpo).map_err(|_| ErroComando::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroComando::CorpoInvalido)?;
        let acao = match objeto.get("action") {
            Some(Value::String(texto)) => texto.as_str(),
            Some(_) => return Err(ErroComando::AcaoDesconhecida),
            None => return Err(ErroComando::CampoAusente),
        };
        match acao {
            "kick" => {
                let sessao = objeto.get("session_id").ok_or(ErroComando::CampoAusente)?;
                let session_id = sessao
                    .as_u64()
                    .filter(|id| *id > 0)
                    .ok_or(ErroComando::SessaoInvalida)?;
                Ok(Self::Kick { session_id })
            }
            "broadcast" => {
                let message = objeto
                    .get("message")
                    .and_then(Value::as_str)
                    .ok_or(ErroComando::CampoAusente)?;
                if message.trim().is_empty() {
                    return Err(ErroComando::MensagemVazia);
                }
                if message.chars().count() > MENSAGEM_MAX {
                    return Err(ErroComando::MensagemLonga);
                }
                let escopo = escopo_de(objeto.get("scope"))?;
                Ok(Self::Broadcast {
                    message: message.to_string(),
                    escopo,
                })
            }
            _ => Err(ErroComando::AcaoDesconhecida),
        }
    }

    /// Nome estável da ação para auditoria e log.
    #[must_use]
    pub fn acao(&self) -> &'static str {
        match self {
            Self::Kick { .. } => "kick",
            Self::Broadcast { .. } => "broadcast",
        }
    }
}

fn escopo_de(valor: Option<&Value>) -> Result<EscopoBroadcast, ErroComando> {
    let Some(valor) = valor else {
        return Ok(EscopoBroadcast::Todos);
    };
    let escopo = match valor {
        Value::String(texto) => match texto.as_str() {
            "all" => EscopoBroadcast::Todos,
            outro => {
                let (grupo, canal) = outro.split_once(':').ok_or(ErroComando::EscopoInvalido)?;
                return escopo_de_canal(grupo, canal);
            }
        },
        Value::Object(mapa) => {
            let todos = mapa.get("all");
            let grupo = mapa.get("group_id");
            let canal = mapa.get("channel");
            match (todos, grupo, canal) {
                (Some(Value::Bool(true)), None, None) => EscopoBroadcast::Todos,
                (None, Some(grupo), Some(canal)) => {
                    let grupo = grupo
                        .as_i64()
                        .and_then(|valor| i16::try_from(valor).ok())
                        .ok_or(ErroComando::EscopoInvalido)?;
                    let canal = canal
                        .as_i64()
                        .and_then(|valor| i16::try_from(valor).ok())
                        .ok_or(ErroComando::EscopoInvalido)?;
                    let escopo = EscopoBroadcast::Canal { grupo, canal };
                    if !escopo.valido() {
                        return Err(ErroComando::EscopoInvalido);
                    }
                    escopo
                }
                _ => return Err(ErroComando::EscopoInvalido),
            }
        }
        _ => return Err(ErroComando::EscopoInvalido),
    };
    if !escopo.valido() {
        return Err(ErroComando::EscopoInvalido);
    }
    Ok(escopo)
}

fn escopo_de_canal(grupo: &str, canal: &str) -> Result<EscopoBroadcast, ErroComando> {
    let grupo = grupo
        .parse::<i16>()
        .map_err(|_| ErroComando::EscopoInvalido)?;
    let canal = canal
        .parse::<i16>()
        .map_err(|_| ErroComando::EscopoInvalido)?;
    let escopo = EscopoBroadcast::Canal { grupo, canal };
    if escopo.valido() {
        Ok(escopo)
    } else {
        Err(ErroComando::EscopoInvalido)
    }
}

/// Confere o token apresentado contra o token configurado em tempo constante.
///
/// Token esperado vazio fecha o controle: nenhum valor apresentado é aceito.
#[must_use]
pub fn autorizar_token(apresentado: &str, esperado: &str) -> bool {
    !esperado.is_empty() && iguais(apresentado.trim(), esperado)
}

/// Papel permitido no controle: ausente ou diferente de `member`.
#[must_use]
pub fn papel_permitido(papel: Option<&str>) -> bool {
    !papel.is_some_and(|valor| valor.eq_ignore_ascii_case("member"))
}

fn iguais(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

#[cfg(test)]
#[path = "controle_testes.rs"]
mod testes;
