//! Provisionamento de conta de jogo — `POST /accounts` (`RF-POR-004`, `ADR-POR-0002`).
//!
//! O portal autentica a pessoa e delega a escrita ao `wyd-admin`, dono da escrita em `game`
//! (`ADR-POR-0002`). A forma pura da ação vive aqui: leitura do corpo, regra de login, teto de
//! cinco contas e o estado devolvido no `201`. A escrita real — `INSERT` em `game.account` e
//! `game.account_wallet` mais `ops.audit_log` — fica em [`crate::banco`], porque as três precisam
//! commitar juntas.
//!
//! A senha e o PIN chegam já hasheados do portal (Argon2id); o admin não vê texto claro e não
//! reimplementa hash. O schema exige o prefixo `$argon2id$` (`0005`), e a validação repete a
//! regra para responder `422` antes de tocar o banco.

use crate::contrato::erro::ErroContrato;
use serde_json::{json, Value};

/// Teto de contas por pessoa (`RF-POR-004`, `ux_account_slot`).
pub const MAX_CONTAS: i64 = 5;
/// Tamanho mínimo do login de jogo (`ck_account_login_len`).
pub const LOGIN_MIN: usize = 4;
/// Tamanho máximo do login de jogo (`ck_account_login_len`).
pub const LOGIN_MAX: usize = 16;
/// Prefixo obrigatório do hash de senha e PIN (`ck_account_senha_hasheada`).
pub const HASH_ARGON2ID: &str = "$argon2id$";

/// Erro do provisionamento, mapeado para o envelope do contrato C4 (§3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroConta {
    /// JSON inválido, campo ausente ou tipo errado (`400`).
    CorpoInvalido,
    /// `X-Person-Id` ausente, inválido ou diferente do corpo (`400`).
    PessoaInvalida,
    /// Login fora da forma, hash sem prefixo Argon2id ou pessoa inexistente (`422`/`404`).
    RegraViolacao,
    /// Pessoa inexistente em `portal.person` (`404`).
    PessoaNaoEncontrada,
    /// Quinta conta já usada (`409`).
    SemVaga,
    /// Login já usado por outra conta (`409`).
    LoginEmUso,
    /// Falha de banco ou de privilégio (`503`).
    BancoIndisponivel,
    /// Mesma chave com corpo diferente (`409`).
    IdempotenciaReusada,
    /// Mesma chave ainda em execução (`409`).
    IdempotenciaEmExecucao,
    /// Falha inesperada, inclusive deadline da transação (`500`).
    ErroInterno,
}

impl ErroConta {
    /// Status HTTP do erro.
    pub fn status(self) -> u16 {
        match self {
            ErroConta::CorpoInvalido | ErroConta::PessoaInvalida => 400,
            ErroConta::RegraViolacao => 422,
            ErroConta::PessoaNaoEncontrada => 404,
            ErroConta::SemVaga | ErroConta::LoginEmUso => 409,
            ErroConta::IdempotenciaReusada | ErroConta::IdempotenciaEmExecucao => 409,
            ErroConta::BancoIndisponivel => 503,
            ErroConta::ErroInterno => 500,
        }
    }

    /// Código estável do envelope de erro.
    pub fn codigo(self) -> &'static str {
        match self {
            ErroConta::CorpoInvalido => "ADM_INVALID_BODY",
            ErroConta::PessoaInvalida => "ADM_INVALID_HEADER",
            ErroConta::RegraViolacao => "ADM_RULE_VIOLATION",
            ErroConta::PessoaNaoEncontrada => "ADM_NOT_FOUND",
            ErroConta::SemVaga => "ADM_ACCOUNT_LIMIT",
            ErroConta::LoginEmUso => "ADM_LOGIN_TAKEN",
            ErroConta::BancoIndisponivel => "ADM_DB_UNAVAILABLE",
            ErroConta::IdempotenciaReusada => "ADM_IDEMPOTENCY_KEY_REUSED",
            ErroConta::IdempotenciaEmExecucao => "ADM_IDEMPOTENCY_IN_PROGRESS",
            ErroConta::ErroInterno => "ADM_INTERNAL",
        }
    }
}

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
        if self.person_id <= 0 {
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

#[cfg(test)]
mod testes {
    use super::*;

    const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA$Zml4dHVyZQ";

    fn corpo() -> CorpoConta {
        CorpoConta {
            person_id: 7,
            login: "jogador.1".into(),
            password_hash: HASH.into(),
            pin_hash: HASH.into(),
        }
    }

    #[test]
    fn corpo_valido_e_lido() {
        let lido = CorpoConta::de_json(
            &json!({
                "person_id": 7,
                "login": "jogador.1",
                "password_hash": HASH,
                "pin_hash": HASH,
            })
            .to_string(),
        )
        .unwrap();
        assert_eq!(lido, corpo());
        assert_eq!(lido.validar(), Ok(()));
    }

    #[test]
    fn campo_ausente_ou_tipo_errado_e_400() {
        assert_eq!(
            CorpoConta::de_json(
                r#"{"login":"jogador","password_hash":"$argon2id$x","pin_hash":"$argon2id$x"}"#
            ),
            Err(ErroConta::CorpoInvalido)
        );
        assert_eq!(
            CorpoConta::de_json(
                r#"{"person_id":"7","login":"jogador","password_hash":"$argon2id$x","pin_hash":"$argon2id$x"}"#
            ),
            Err(ErroConta::CorpoInvalido)
        );
        assert_eq!(
            CorpoConta::de_json("não é json"),
            Err(ErroConta::CorpoInvalido)
        );
    }

    #[test]
    fn login_e_hash_fora_da_regra_sao_422() {
        let mut c = corpo();
        c.login = "ab".into();
        assert_eq!(c.validar(), Err(ErroConta::RegraViolacao));

        c.login = " joga dor".into();
        assert_eq!(c.validar(), Err(ErroConta::RegraViolacao));

        c.login = "jogador.1".into();
        c.password_hash = "texto".into();
        assert_eq!(c.validar(), Err(ErroConta::RegraViolacao));

        c.password_hash = HASH.into();
        c.person_id = 0;
        assert_eq!(c.validar(), Err(ErroConta::RegraViolacao));
    }

    #[test]
    fn resposta_nao_expoe_hash_nem_pin() {
        let resposta = RespostaConta {
            id: 9,
            slot: 1,
            coin: 0,
            audit_id: 3,
        };
        let valor: Value = serde_json::from_str(&resposta.para_json()).unwrap();
        assert_eq!(valor["id"], 9);
        assert_eq!(valor["slot"], 1);
        assert_eq!(valor["coin"], 0);
        assert_eq!(valor["status"], "active");
        assert!(valor.get("password_hash").is_none());
        assert!(valor.get("pin_hash").is_none());
    }
}

impl ErroContrato for ErroConta {
    fn status(&self) -> u16 {
        ErroConta::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroConta::codigo(*self)
    }
}
