//! Configuração de canal de jogo (`ADM-06`).
//!
//! Regra pura: grupo 0–9, canal 1–10, capacidade e manutenção.

use crate::dominio::erro::ErroDominio;
use serde_json::{json, Value};

/// Menor grupo de instalação aceito pela PK e pelo `CHECK` de `0007`.
pub const GRUPO_MIN: i64 = 0;

/// Maior grupo de instalação aceito pela PK e pelo `CHECK` de `0007`.
pub const GRUPO_MAX: i64 = 9;

/// Primeiro canal jogável; `0` é a linha de status.
pub const CANAL_MIN: i64 = 1;

/// Último canal jogável aceito por `game.server_channel`.
pub const CANAL_MAX: i64 = 10;

/// Teto de `max_players`, igual ao `INTEGER` da coluna.
pub const JOGADORES_MAX: i64 = i32::MAX as i64;

/// Erro da configuração de canal, mapeado para o envelope do contrato C4 (§3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroCanal {
    /// O par `(group_id, channel)` não existe (`404`).
    CanalNaoEncontrado,
    /// Canal `0`, grupo/canal fora da faixa, capacidade negativa ou papel inválido (`422`).
    RegraViolacao,
    /// JSON inválido, campo ausente ou tipo errado (`400`).
    CorpoInvalido,
    /// `X-Staff-Person-Id` ausente ou inválido (`400`).
    StaffInvalido,
    /// Falha de banco ou de privilégio (`503`).
    BancoIndisponivel,
    /// Mesma chave com corpo diferente (`409`).
    IdempotenciaReusada,
    /// Mesma chave ainda em execução (`409`).
    IdempotenciaEmExecucao,
    /// Falha inesperada, inclusive deadline da transação (`500`).
    ErroInterno,
}

impl ErroCanal {
    /// Status HTTP do erro.
    pub fn status(self) -> u16 {
        match self {
            ErroCanal::CanalNaoEncontrado => 404,
            ErroCanal::RegraViolacao => 422,
            ErroCanal::CorpoInvalido | ErroCanal::StaffInvalido => 400,
            ErroCanal::IdempotenciaReusada | ErroCanal::IdempotenciaEmExecucao => 409,
            ErroCanal::BancoIndisponivel => 503,
            ErroCanal::ErroInterno => 500,
        }
    }

    /// Código estável do envelope de erro.
    pub fn codigo(self) -> &'static str {
        match self {
            ErroCanal::CanalNaoEncontrado => "ADM_NOT_FOUND",
            ErroCanal::RegraViolacao => "ADM_RULE_VIOLATION",
            ErroCanal::CorpoInvalido => "ADM_INVALID_BODY",
            ErroCanal::StaffInvalido => "ADM_INVALID_HEADER",
            ErroCanal::BancoIndisponivel => "ADM_DB_UNAVAILABLE",
            ErroCanal::IdempotenciaReusada => "ADM_IDEMPOTENCY_KEY_REUSED",
            ErroCanal::IdempotenciaEmExecucao => "ADM_IDEMPOTENCY_IN_PROGRESS",
            ErroCanal::ErroInterno => "ADM_INTERNAL",
        }
    }
}

/// Corpo de `PUT /channels/{group_id}/{channel}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoCanal {
    /// Capacidade do canal; não pode ser negativa.
    pub max_players: i64,
    /// Manutenção do canal.
    pub maintenance: bool,
    /// Papel do canal: `normal` ou `verde`.
    pub role: String,
    /// Canal habilitado para conexão.
    pub enabled: bool,
    /// Nota operacional da revisão; vai para o `detail` do `ops.audit_log`.
    pub note: Option<String>,
}

impl CorpoCanal {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroCanal> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroCanal::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroCanal::CorpoInvalido)?;
        let max_players = objeto
            .get("max_players")
            .and_then(Value::as_i64)
            .ok_or(ErroCanal::CorpoInvalido)?;
        let maintenance = objeto
            .get("maintenance")
            .and_then(Value::as_bool)
            .ok_or(ErroCanal::CorpoInvalido)?;
        let role = objeto
            .get("role")
            .and_then(Value::as_str)
            .ok_or(ErroCanal::CorpoInvalido)?
            .to_string();
        let enabled = objeto
            .get("enabled")
            .and_then(Value::as_bool)
            .ok_or(ErroCanal::CorpoInvalido)?;
        let note = objeto
            .get("note")
            .and_then(Value::as_str)
            .map(str::to_string);
        Ok(Self {
            max_players,
            maintenance,
            role,
            enabled,
            note,
        })
    }

    /// Valida as regras do contrato antes de qualquer toque no banco.
    pub fn validar(&self) -> Result<(), ErroCanal> {
        if !(0..=JOGADORES_MAX).contains(&self.max_players)
            || !matches!(self.role.as_str(), "normal" | "verde")
        {
            return Err(ErroCanal::RegraViolacao);
        }
        Ok(())
    }
}

/// O par de identificação é jogável e cabe na faixa fechada de `0007`.
pub fn coordenadas_validas(group_id: i64, channel: i64) -> bool {
    (GRUPO_MIN..=GRUPO_MAX).contains(&group_id) && (CANAL_MIN..=CANAL_MAX).contains(&channel)
}

/// Par `(grupo, canal)` lido do caminho, já no tipo da coluna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CoordenadaCanal {
    grupo: i16,
    canal: i16,
}

impl CoordenadaCanal {
    /// Aceita o par que cabe em `SMALLINT`; a faixa jogável é conferida na ação.
    #[must_use]
    pub fn novo(grupo: i64, canal: i64) -> Option<Self> {
        Some(Self {
            grupo: i16::try_from(grupo).ok()?,
            canal: i16::try_from(canal).ok()?,
        })
    }

    /// Grupo da instalação.
    #[must_use]
    pub fn grupo(self) -> i16 {
        self.grupo
    }

    /// Canal jogável.
    #[must_use]
    pub fn canal(self) -> i16 {
        self.canal
    }
}

/// Estado do canal devolvido no `200`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaCanal {
    /// Grupo da instalação.
    pub group_id: i16,
    /// Canal jogável (1–10).
    pub channel: i16,
    /// Host da instalação, preservado pela ação.
    pub host: String,
    /// Endpoint de status, preservado pela ação.
    pub status_url: String,
    /// Canal habilitado.
    pub enabled: bool,
    /// Capacidade gravada.
    pub max_players: i32,
    /// Manutenção gravada.
    pub maintenance: bool,
    /// Papel gravado.
    pub role: String,
    /// Nota operacional, preservada pela ação.
    pub note: String,
    /// Instante do trigger `trg_server_channel_set_updated_at`, em UTC.
    pub updated_at: String,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaCanal {
    /// Serializa o estado gravado, sem PII e sem campo interno.
    pub fn para_json(&self) -> String {
        json!({
            "group_id": self.group_id,
            "channel": self.channel,
            "host": self.host,
            "status_url": self.status_url,
            "enabled": self.enabled,
            "max_players": self.max_players,
            "maintenance": self.maintenance,
            "role": self.role,
            "note": self.note,
            "updated_at": self.updated_at,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}

impl ErroDominio for ErroCanal {
    fn status(&self) -> u16 {
        ErroCanal::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroCanal::codigo(*self)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corpo_valido_e_lido() {
        let corpo = CorpoCanal::de_json(
            r#"{"max_players":1500,"maintenance":true,"role":"verde","enabled":false}"#,
        )
        .unwrap();
        assert_eq!(corpo.max_players, 1500);
        assert!(corpo.maintenance);
        assert_eq!(corpo.role, "verde");
        assert!(!corpo.enabled);
        assert_eq!(corpo.validar(), Ok(()));
    }

    #[test]
    fn campo_ausente_ou_tipo_errado_e_400() {
        assert_eq!(
            CorpoCanal::de_json(r#"{"maintenance":false,"role":"normal","enabled":true}"#),
            Err(ErroCanal::CorpoInvalido)
        );
        assert_eq!(
            CorpoCanal::de_json(
                r#"{"max_players":"1000","maintenance":false,"role":"normal","enabled":true}"#
            ),
            Err(ErroCanal::CorpoInvalido)
        );
        assert_eq!(
            CorpoCanal::de_json(r#"{"max_players":1000,"role":"normal","enabled":true}"#),
            Err(ErroCanal::CorpoInvalido)
        );
        assert_eq!(
            CorpoCanal::de_json("não é json"),
            Err(ErroCanal::CorpoInvalido)
        );
    }

    #[test]
    fn capacidade_negativa_e_papel_invalido_sao_422() {
        let mut corpo = CorpoCanal {
            max_players: -1,
            maintenance: false,
            role: "normal".into(),
            enabled: true,
            note: None,
        };
        assert_eq!(corpo.validar(), Err(ErroCanal::RegraViolacao));

        corpo.max_players = 0;
        corpo.role = "staff".into();
        assert_eq!(corpo.validar(), Err(ErroCanal::RegraViolacao));

        corpo.role = "verde".into();
        assert_eq!(corpo.validar(), Ok(()));

        corpo.max_players = JOGADORES_MAX + 1;
        assert_eq!(corpo.validar(), Err(ErroCanal::RegraViolacao));
    }

    #[test]
    fn coordenada_tipada_cabe_na_coluna() {
        assert_eq!(
            CoordenadaCanal::novo(1, 2).map(|par| (par.grupo(), par.canal())),
            Some((1, 2))
        );
        assert_eq!(
            CoordenadaCanal::novo(1, 0).map(|par| (par.grupo(), par.canal())),
            Some((1, 0))
        );
        assert_eq!(CoordenadaCanal::novo(1, 99_999), None);
    }

    #[test]
    fn canal_zero_e_faixas_sao_recusados() {
        assert!(!coordenadas_validas(1, 0));
        assert!(!coordenadas_validas(1, 11));
        assert!(!coordenadas_validas(1, -1));
        assert!(!coordenadas_validas(10, 1));
        assert!(!coordenadas_validas(-1, 1));
        assert!(coordenadas_validas(0, 1));
        assert!(coordenadas_validas(9, 10));
    }

    #[test]
    fn resposta_tem_a_forma_do_contrato() {
        let resposta = RespostaCanal {
            group_id: 1,
            channel: 2,
            host: "127.0.0.1".into(),
            status_url: String::new(),
            enabled: true,
            max_players: 1000,
            maintenance: false,
            role: "verde".into(),
            note: "canal de novato".into(),
            updated_at: "2026-12-01T12:00:00Z".into(),
            audit_id: 9,
        };
        let valor: Value = serde_json::from_str(&resposta.para_json()).unwrap();
        assert_eq!(valor["group_id"], 1);
        assert_eq!(valor["channel"], 2);
        assert_eq!(valor["max_players"], 1000);
        assert_eq!(valor["role"], "verde");
        assert_eq!(valor["audit_id"], 9);
    }
}
