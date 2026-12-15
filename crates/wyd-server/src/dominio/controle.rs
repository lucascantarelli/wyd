//! Regras puras do controle administrativo: comandos, token e papel.

/// Maior corpo JSON aceito pelo controle.
pub const MAX_CORPO: usize = 8 * 1024;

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
        /// Escopo recebido (`all`, `group_id:channel` ou `channel`).
        escopo: String,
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
    /// Interpreta o corpo JSON simples usado pelo controle.
    ///
    /// # Errors
    ///
    /// [`ErroComando`] quando falta campo, a ação é desconhecida, a sessão é inválida ou a
    /// mensagem de broadcast é vazia.
    pub fn de_json(corpo: &str) -> Result<Self, ErroComando> {
        let acao = campo(corpo, "action").ok_or(ErroComando::CampoAusente)?;
        match acao.as_str() {
            "kick" => {
                let sessao = campo(corpo, "session_id").ok_or(ErroComando::CampoAusente)?;
                let session_id = sessao
                    .parse::<u64>()
                    .map_err(|_| ErroComando::SessaoInvalida)?;
                if session_id == 0 {
                    return Err(ErroComando::SessaoInvalida);
                }
                Ok(Self::Kick { session_id })
            }
            "broadcast" => {
                let message = campo(corpo, "message").ok_or(ErroComando::CampoAusente)?;
                if message.is_empty() {
                    return Err(ErroComando::MensagemVazia);
                }
                let escopo = campo(corpo, "scope").unwrap_or_else(|| String::from("all"));
                Ok(Self::Broadcast { message, escopo })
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

fn campo(corpo: &str, nome: &str) -> Option<String> {
    let chave = format!("\"{nome}\"");
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    if let Some(resto) = resto.strip_prefix('"') {
        let fim = resto.find('"')?;
        return Some(resto[..fim].to_string());
    }
    let fim = resto
        .find(|c: char| c == ',' || c == '}' || c.is_whitespace())
        .unwrap_or(resto.len());
    Some(resto[..fim].to_string())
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
mod testes {
    use super::*;

    #[test]
    fn interpreta_kick_e_broadcast_com_escopo_padrao() {
        assert_eq!(
            Comando::de_json("{\"action\":\"kick\",\"session_id\":88}"),
            Ok(Comando::Kick { session_id: 88 })
        );
        assert_eq!(
            Comando::de_json("{\"action\":\"broadcast\",\"message\":\"oi\"}"),
            Ok(Comando::Broadcast {
                message: String::from("oi"),
                escopo: String::from("all"),
            })
        );
        assert_eq!(
            Comando::de_json("{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":\"1:2\"}"),
            Ok(Comando::Broadcast {
                message: String::from("oi"),
                escopo: String::from("1:2"),
            })
        );
    }

    #[test]
    fn recusa_campos_e_valores_invalidos_com_motivo_tipado() {
        assert_eq!(Comando::de_json("{}"), Err(ErroComando::CampoAusente));
        assert_eq!(
            Comando::de_json("{\"action\":\"nada\"}"),
            Err(ErroComando::AcaoDesconhecida)
        );
        assert_eq!(
            Comando::de_json("{\"action\":\"kick\"}"),
            Err(ErroComando::CampoAusente)
        );
        assert_eq!(
            Comando::de_json("{\"action\":\"kick\",\"session_id\":0}"),
            Err(ErroComando::SessaoInvalida)
        );
        assert_eq!(
            Comando::de_json("{\"action\":\"kick\",\"session_id\":\"x\"}"),
            Err(ErroComando::SessaoInvalida)
        );
        assert_eq!(
            Comando::de_json("{\"action\":\"broadcast\"}"),
            Err(ErroComando::CampoAusente)
        );
        assert_eq!(
            Comando::de_json("{\"action\":\"broadcast\",\"message\":\"\"}"),
            Err(ErroComando::MensagemVazia)
        );
    }

    #[test]
    fn token_vazio_fecha_e_token_certo_autoriza() {
        assert!(!autorizar_token("", ""));
        assert!(!autorizar_token("segredo", ""));
        assert!(!autorizar_token("outro", "segredo"));
        assert!(!autorizar_token("segredx", "segredo"));
        assert!(autorizar_token(" segredo ", "segredo"));
    }

    #[test]
    fn papel_member_e_negado_e_ausente_ou_admin_e_permitido() {
        assert!(!papel_permitido(Some("member")));
        assert!(!papel_permitido(Some("MEMBER")));
        assert!(papel_permitido(None));
        assert!(papel_permitido(Some("admin")));
    }
}
