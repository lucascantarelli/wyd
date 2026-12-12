//! transmissao — regra pura do agregado, sem I/O.

use super::*;
use serde_json::{json, Value};

/// Tamanho máximo da mensagem do broadcast, em caracteres.
pub const MENSAGEM_MAX: usize = 200;
/// Menor grupo aceito pelo contrato (`game.server_channel`).
pub const GRUPO_MIN: i16 = 0;
/// Maior grupo aceito pelo contrato (`game.server_channel`).
pub const GRUPO_MAX: i16 = 9;
/// Menor canal jogável aceito pelo contrato (`game.server_channel`).
pub const CANAL_MIN: i16 = 1;
/// Maior canal jogável aceito pelo contrato (`game.server_channel`).
pub const CANAL_MAX: i16 = 10;

/// Escopo de `POST /broadcasts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscopoBroadcast {
    /// Um canal jogável específico.
    Canal {
        /// Grupo da instalação.
        group_id: i16,
        /// Canal jogável.
        channel: i16,
    },
    /// Todos os processos de canal configurados.
    Todos,
}

impl EscopoBroadcast {
    /// Alvo estável de `ops.audit_log`.
    pub fn alvo(self) -> String {
        match self {
            EscopoBroadcast::Canal { group_id, channel } => {
                format!("channel:{group_id}:{channel}")
            }
            EscopoBroadcast::Todos => "all".to_string(),
        }
    }

    /// Forma do escopo no corpo enviado ao `wyd-server`.
    pub fn para_json(self) -> Value {
        match self {
            EscopoBroadcast::Canal { group_id, channel } => {
                json!({ "group_id": group_id, "channel": channel })
            }
            EscopoBroadcast::Todos => json!({ "all": true }),
        }
    }
}

/// Corpo de `POST /broadcasts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoBroadcast {
    /// Texto puro enviado aos jogadores.
    pub message: String,
    /// Canal específico ou todos os canais.
    pub scope: EscopoBroadcast,
}

impl CorpoBroadcast {
    /// Lê o corpo JSON, exigindo `message` e um escopo exclusivo.
    pub fn de_json(texto: &str) -> Result<Self, ErroControle> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroControle::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroControle::CorpoInvalido)?;
        let message = objeto
            .get("message")
            .and_then(Value::as_str)
            .ok_or(ErroControle::CorpoInvalido)?
            .to_string();
        let escopo = objeto
            .get("scope")
            .and_then(Value::as_object)
            .ok_or(ErroControle::CorpoInvalido)?;
        let todos = escopo.get("all");
        let group_id = escopo.get("group_id");
        let channel = escopo.get("channel");

        let scope = match (todos, group_id, channel) {
            (Some(Value::Bool(true)), None, None) => EscopoBroadcast::Todos,
            (None, Some(group_id), Some(channel)) => {
                let group_id = group_id
                    .as_i64()
                    .and_then(|valor| i16::try_from(valor).ok())
                    .ok_or(ErroControle::RegraViolacao)?;
                let channel = channel
                    .as_i64()
                    .and_then(|valor| i16::try_from(valor).ok())
                    .ok_or(ErroControle::RegraViolacao)?;
                EscopoBroadcast::Canal { group_id, channel }
            }
            _ => return Err(ErroControle::RegraViolacao),
        };

        Ok(Self { message, scope })
    }

    /// Valida mensagem (1–200 caracteres) e coordenadas do canal.
    pub fn validar(&self) -> Result<(), ErroControle> {
        let tamanho = self.message.chars().count();
        if !(1..=MENSAGEM_MAX).contains(&tamanho) || self.message.trim().is_empty() {
            return Err(ErroControle::RegraViolacao);
        }
        if let EscopoBroadcast::Canal { group_id, channel } = self.scope {
            if !(GRUPO_MIN..=GRUPO_MAX).contains(&group_id)
                || !(CANAL_MIN..=CANAL_MAX).contains(&channel)
            {
                return Err(ErroControle::RegraViolacao);
            }
        }
        Ok(())
    }
}

/// Estado devolvido no `200` do broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RespostaBroadcast {
    /// Quantidade de jogadores alcançados, somada dos processos de canal.
    pub delivered_to: u32,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaBroadcast {
    /// Serializa o corpo de sucesso do contrato.
    pub fn para_json(&self) -> String {
        json!({
            "delivered_to": self.delivered_to,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}
