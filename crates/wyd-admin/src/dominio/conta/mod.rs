//! Provisionamento de conta de jogo — `POST /accounts` (`RF-POR-004`, `ADR-POR-0002`).
//!
//! O portal autentica a pessoa e delega a escrita ao `wyd-admin`, dono da escrita em `game`
//! (`ADR-POR-0002`). A forma pura da ação vive aqui: leitura do corpo, regra de login, teto de
//! cinco contas e o estado devolvido no `201`. A escrita real — `INSERT` em `game.account` e
//! `game.account_wallet` mais `ops.audit_log` — fica em [`crate::bootstrap::banco`], porque as três precisam
//! commitar juntas.
//!
//! A senha e o PIN chegam já hasheados do portal (Argon2id); o admin não vê texto claro e não
//! reimplementa hash. O schema exige o prefixo `$argon2id$` (`0005`), e a validação repete a
//! regra para responder `422` antes de tocar o banco.
use crate::dominio::erro::ErroDominio;

pub mod cadastro;
pub mod identificador;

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

impl ErroDominio for ErroConta {
    fn status(&self) -> u16 {
        ErroConta::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroConta::codigo(*self)
    }
}

#[cfg(test)]
mod testes {
    use super::cadastro::*;
    use super::*;
    use serde_json::{json, Value};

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
