//! cadastro — regra pura do agregado, sem I/O.

use super::*;
use serde_json::{json, Value};

/// Teto de contas por pessoa (`RF-POR-004`, `ux_account_slot`).
pub const MAX_CONTAS: i64 = 5;
/// Tamanho mínimo do login de jogo (`ck_account_login_len`).
pub const LOGIN_MIN: usize = 4;
/// Tamanho máximo do login de jogo (`ck_account_login_len`).
pub const LOGIN_MAX: usize = 16;
/// Prefixo obrigatório do hash de senha e PIN (`ck_account_senha_hasheada`).
pub const HASH_ARGON2ID: &str = "$argon2id$";

/// Corpo de `POST /accounts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpoConta {
    /// Pessoa do portal dona da conta (`portal.person.id`).
    pub person_id: i64,
    /// Login de jogo, 4–16 caracteres `[A-Za-z0-9_.-]`.
    pub login: String,
    /// Hash Argon2id da senha de jogo.
    pub password_hash: String,
    /// Hash Argon2id do PIN de jogo.
    pub pin_hash: String,
}

impl CorpoConta {
    /// Lê o corpo JSON, recusando campo ausente ou de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroConta> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroConta::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroConta::CorpoInvalido)?;
        let person_id = objeto
            .get("person_id")
            .and_then(Value::as_i64)
            .ok_or(ErroConta::CorpoInvalido)?;
        let login = objeto
            .get("login")
            .and_then(Value::as_str)
            .ok_or(ErroConta::CorpoInvalido)?
            .to_string();
        let password_hash = objeto
            .get("password_hash")
            .and_then(Value::as_str)
            .ok_or(ErroConta::CorpoInvalido)?
            .to_string();
        let pin_hash = objeto
            .get("pin_hash")
            .and_then(Value::as_str)
            .ok_or(ErroConta::CorpoInvalido)?
            .to_string();
        Ok(Self {
            person_id,
            login,
            password_hash,
            pin_hash,
        })
    }

    /// Valida a forma antes de qualquer toque no banco.
    pub fn validar(&self) -> Result<(), ErroConta> {
        if !super::identificador::identificador_valido(self.person_id) {
            return Err(ErroConta::RegraViolacao);
        }
        let login = self.login.as_str();
        if !(LOGIN_MIN..=LOGIN_MAX).contains(&login.chars().count())
            || login.trim() != login
            || !login
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        {
            return Err(ErroConta::RegraViolacao);
        }
        if !self.password_hash.starts_with(HASH_ARGON2ID)
            || !self.pin_hash.starts_with(HASH_ARGON2ID)
            || self.password_hash.len() > 255
            || self.pin_hash.len() > 255
        {
            return Err(ErroConta::RegraViolacao);
        }
        Ok(())
    }
}

/// Estado da conta devolvido no `201`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaConta {
    /// Identificador de `game.account`.
    pub id: i64,
    /// Vaga ocupada (1–5).
    pub slot: i16,
    /// Saldo inicial da carteira; sempre zero na criação.
    pub coin: i64,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaConta {
    /// Serializa o estado gravado, sem hash, PIN ou token.
    pub fn para_json(&self) -> String {
        json!({
            "id": self.id,
            "slot": self.slot,
            "status": "active",
            "coin": self.coin,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}
