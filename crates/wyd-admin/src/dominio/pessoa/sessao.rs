//! Sessão revogável do portal (`G3`), no envelope do contrato C4.
//!
//! O portal assina o cookie e manda o hash SHA-256 do `jti` para o gateway. O gateway só aceita
//! hash hexadecimal de 64 caracteres, e-mail ausente não existe aqui: a pessoa está no caminho ou
//! no corpo, e o banco decide se ela existe.

use crate::dominio::erro::ErroDominio;
use serde_json::Value;

/// Tamanho do hash SHA-256 em hexadecimal.
pub const HASH_HEX_LEN: usize = 64;
/// Teto do agente do navegador gravado na sessão.
pub const AGENTE_MAX: usize = 512;
/// Teto do IP em texto (IPv6 com zona é o maior caso).
pub const IP_MAX: usize = 64;

/// Falha das rotas de sessão do portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroPessoa {
    /// Corpo, hash, IP ou agente fora do contrato (`400`).
    Corpo,
    /// Sessão ausente, revogada ou vencida (`404`).
    Ausente,
    /// Conexão, pool ou permissão de banco falharam (`503`).
    Indisponivel,
    /// Falha inesperada de consulta (`500`).
    Interno,
}

impl ErroDominio for ErroPessoa {
    fn status(&self) -> u16 {
        match self {
            Self::Corpo => 400,
            Self::Ausente => 404,
            Self::Indisponivel => 503,
            Self::Interno => 500,
        }
    }

    fn codigo(&self) -> &'static str {
        match self {
            Self::Corpo => "ADM_INVALID_BODY",
            Self::Ausente => "ADM_NOT_FOUND",
            Self::Indisponivel => "ADM_DB_UNAVAILABLE",
            Self::Interno => "ADM_INTERNAL",
        }
    }
}

/// Verdadeiro para hash SHA-256 em hexadecimal minúsculo.
#[must_use]
pub fn hash_valido(hash: &str) -> bool {
    hash.len() == HASH_HEX_LEN
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Verdadeiro para instante `AAAA-MM-DDTHH:MM:SS[.mmm]Z`.
#[must_use]
pub fn instante_valido(texto: &str) -> bool {
    let bytes = texto.as_bytes();
    if bytes.len() < 20 || !texto.ends_with('Z') {
        return false;
    }
    let corpo = &texto[..texto.len() - 1];
    let (data, hora) = match corpo.split_once('T') {
        Some(par) => par,
        None => return false,
    };
    if data.len() != 10 || hora.len() < 8 {
        return false;
    }
    let posicoes = [(4, b'-'), (7, b'-')];
    for (indice, esperado) in posicoes {
        if data.as_bytes().get(indice) != Some(&esperado) {
            return false;
        }
    }
    let digitos = data
        .bytes()
        .enumerate()
        .all(|(indice, byte)| matches!(indice, 4 | 7) || byte.is_ascii_digit());
    if !digitos || hora.len() > 12 {
        return false;
    }
    let hora_ok = hora.bytes().enumerate().all(|(indice, byte)| match indice {
        2 | 5 => byte == b':',
        8 => byte == b'.',
        _ => byte.is_ascii_digit(),
    });
    let numero = |trecho: &str| trecho.parse::<u32>().ok();
    let faixas = numero(&data[5..7]).is_some_and(|mes| (1..=12).contains(&mes))
        && numero(&data[8..10]).is_some_and(|dia| (1..=31).contains(&dia))
        && numero(&hora[0..2]).is_some_and(|h| h < 24)
        && numero(&hora[3..5]).is_some_and(|m| m < 60)
        && numero(&hora[6..8]).is_some_and(|s| s <= 60);
    hora_ok && faixas
}

/// Corpo de `POST /portal-sessions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoSessao {
    /// Pessoa dona da sessão.
    pub person_id: i64,
    /// Hash SHA-256 do `jti` do cookie.
    pub token_hash: String,
    /// IP do login, quando o transporte o conhece.
    pub ip: Option<String>,
    /// Agente do navegador; vazio quando ausente.
    pub user_agent: String,
    /// Validade em RFC 3339 UTC.
    pub expires_at: String,
}

impl CorpoSessao {
    /// Lê o corpo JSON, recusando tipo errado em qualquer campo.
    ///
    /// # Errors
    ///
    /// [`ErroPessoa::Corpo`] quando o JSON não é objeto ou um campo obrigatório falta.
    pub fn de_json(texto: &str) -> Result<Self, ErroPessoa> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroPessoa::Corpo)?;
        let objeto = valor.as_object().ok_or(ErroPessoa::Corpo)?;
        let person_id = objeto
            .get("person_id")
            .and_then(Value::as_i64)
            .ok_or(ErroPessoa::Corpo)?;
        let token_hash = objeto
            .get("token_hash")
            .and_then(Value::as_str)
            .ok_or(ErroPessoa::Corpo)?
            .to_string();
        let ip = match objeto.get("ip") {
            None | Some(Value::Null) => None,
            Some(Value::String(texto)) => Some(texto.clone()),
            Some(_) => return Err(ErroPessoa::Corpo),
        };
        let user_agent = match objeto.get("user_agent") {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(texto)) => texto.clone(),
            Some(_) => return Err(ErroPessoa::Corpo),
        };
        let expires_at = objeto
            .get("expires_at")
            .and_then(Value::as_str)
            .ok_or(ErroPessoa::Corpo)?
            .to_string();
        Ok(Self {
            person_id,
            token_hash,
            ip,
            user_agent,
            expires_at,
        })
    }

    /// Valida identificador, hash, IP, agente e instante.
    ///
    /// # Errors
    ///
    /// [`ErroPessoa::Corpo`] quando qualquer campo está fora do contrato.
    pub fn validar(&self) -> Result<(), ErroPessoa> {
        if self.person_id <= 0
            || !hash_valido(&self.token_hash)
            || !instante_valido(&self.expires_at)
            || self.user_agent.chars().count() > AGENTE_MAX
            || self
                .ip
                .as_deref()
                .is_some_and(|ip| ip.chars().count() > IP_MAX)
        {
            return Err(ErroPessoa::Corpo);
        }
        Ok(())
    }

    /// Agente já cortado no teto do contrato.
    #[must_use]
    pub fn agente(&self) -> &str {
        &self.user_agent
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn hash_so_aceita_64_hex_minusculo() {
        assert!(hash_valido(&"a".repeat(64)));
        assert!(hash_valido(&"0123456789abcdef".repeat(4)));
        assert!(!hash_valido(&"a".repeat(63)));
        assert!(!hash_valido(&"A".repeat(64)));
        assert!(!hash_valido(&"g".repeat(64)));
    }

    #[test]
    fn instante_aceita_rfc_3339_utc_com_e_sem_milissegundo() {
        assert!(instante_valido("2026-12-13T10:00:00Z"));
        assert!(instante_valido("2026-12-13T10:00:00.123Z"));
        assert!(!instante_valido("2026-12-13 10:00:00Z"));
        assert!(!instante_valido("2026-12-13T10:00:00"));
        assert!(!instante_valido("2026-13-13T10:00:00Z"));
    }

    #[test]
    fn corpo_valido_passa() {
        let corpo = CorpoSessao::de_json(&format!(
            r#"{{"person_id":7,"token_hash":"{}","ip":"10.0.0.1","user_agent":"navegador","expires_at":"2026-12-13T18:00:00.000Z"}}"#,
            "b".repeat(64)
        ))
        .expect("corpo");
        assert_eq!(corpo.validar(), Ok(()));
        assert_eq!(corpo.agente(), "navegador");
    }

    #[test]
    fn corpo_recusa_campo_ausente_e_tipo_errado() {
        assert_eq!(CorpoSessao::de_json("{}"), Err(ErroPessoa::Corpo));
        assert_eq!(
            CorpoSessao::de_json(r#"{"person_id":"7"}"#),
            Err(ErroPessoa::Corpo)
        );
        assert_eq!(
            CorpoSessao::de_json(&format!(
                r#"{{"person_id":7,"token_hash":"{}","ip":7,"expires_at":"2026-12-13T18:00:00Z"}}"#,
                "c".repeat(64)
            )),
            Err(ErroPessoa::Corpo)
        );
    }

    #[test]
    fn validar_recusa_hash_curto_e_pessoa_zero() {
        let base = CorpoSessao {
            person_id: 0,
            token_hash: "d".repeat(64),
            ip: None,
            user_agent: String::new(),
            expires_at: "2026-12-13T18:00:00Z".to_string(),
        };
        assert_eq!(base.validar(), Err(ErroPessoa::Corpo));
        let corpo = CorpoSessao {
            person_id: 7,
            token_hash: "d".repeat(10),
            ..base
        };
        assert_eq!(corpo.validar(), Err(ErroPessoa::Corpo));
    }

    #[test]
    fn cada_falha_tem_status_e_codigo_do_contrato() {
        for (erro, status, codigo) in [
            (ErroPessoa::Corpo, 400, "ADM_INVALID_BODY"),
            (ErroPessoa::Ausente, 404, "ADM_NOT_FOUND"),
            (ErroPessoa::Indisponivel, 503, "ADM_DB_UNAVAILABLE"),
            (ErroPessoa::Interno, 500, "ADM_INTERNAL"),
        ] {
            assert_eq!(erro.status(), status, "{erro:?}");
            assert_eq!(erro.codigo(), codigo, "{erro:?}");
        }
    }
}
