//! Escopo de alcance do broadcast (`POST /broadcasts`).

use serde_json::{json, Value};

/// Escopo de `POST /broadcasts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscopoBroadcastDb {
    /// Um canal específico.
    Canal {
        /// Grupo do canal.
        group_id: i16,
        /// Número do canal dentro do grupo.
        channel: i16,
    },
    /// Todos os canais.
    Todos,
}

impl EscopoBroadcastDb {
    /// Alvo estável de `ops.audit_log`.
    pub fn alvo(self) -> String {
        match self {
            EscopoBroadcastDb::Canal { group_id, channel } => {
                format!("channel:{group_id}:{channel}")
            }
            EscopoBroadcastDb::Todos => "all".to_string(),
        }
    }

    /// Forma do escopo no corpo enviado ao `wyd-server`.
    pub fn para_json(self) -> Value {
        match self {
            EscopoBroadcastDb::Canal { group_id, channel } => {
                json!({ "group_id": group_id, "channel": channel })
            }
            EscopoBroadcastDb::Todos => json!({ "all": true }),
        }
    }
}
