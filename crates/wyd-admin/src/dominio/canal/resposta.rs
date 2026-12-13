//! Estado do canal devolvido no `200` de `PUT /channels/{group_id}/{channel}` (`ADM-06`).
//!
//! A serialização é o contrato C4 §4.3: nomes de campo em `snake_case`, sem PII e
//! sem campo interno. Fica separado de `configuracao.rs` para manter o teto de 300
//! linhas por arquivo.

use serde_json::json;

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

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::Value;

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
