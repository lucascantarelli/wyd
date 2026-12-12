//! Idempotência do contrato C4: chave, replay, conflito e consulta.
//!
//! A forma é a de [contrato C4](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md)
//! §2 e a da página `planejamento-0.1.0/wyd-admin/docs/roadmap/WYDADM-03.md`.
//!
//! ## Escopo desta entrega
//!
//! Aqui moram as funções **puras** que o contrato exige: validação da chave
//! (`16–64` caracteres `[A-Za-z0-9_-]`), hash SHA-256 do JSON canônico (chaves
//! ordenadas, sem espaço) e o mapeamento de erro para status e código.
//!
//! O hash e o parser JSON usam crates auditados já presentes no repositório:
//! `sha2` 0.11.2 (também em `wyd-db`) e `serde_json` 1.0.154 com
//! `float_roundtrip` (também em `wyd-launcher`). Não há SHA-256 nem parser JSON
//! escritos à mão; a única lógica própria é a **ordenação de chaves** do JSON
//! canônico, que roda sobre `serde_json::Value`.
//!
//! O `RegistroIdempotencia` é uma **implementação de referência em memória**,
//! usada por teste unitário e de contrato para provar replay, conflito e
//! retomada de falha. A persistência real é `ops.idempotency_record` (migração
//! `0033`), escrita e fechada na mesma transação da ação. Esse nível depende do
//! módulo `banco`, que ainda não existe: a rota `GET /actions/{key}` só devolve
//! o corpo gravado quando recebe um registrador com a consulta; o processo em
//! produção continua sem banco e esse caminho está **pendente de banco**.
//!
//! Nada aqui finge durabilidade: o registro em memória não sobrevive ao
//! processo e não substitui a tabela.

pub mod chave;
pub mod resumo;

#[cfg(test)]
use self::chave::chave_valida;
use self::resumo::hash_canonico;

/// Erro tipado do contrato C4 (§3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroIdempotencia {
    /// Mutação sem `Idempotency-Key` (`428`).
    ChaveAusente,
    /// Chave fora do formato (`400`).
    ChaveInvalida,
    /// Mesma chave com corpo diferente (`409`).
    CorpoDivergente,
    /// Mesma chave ainda em execução (`409`).
    EmExecucao,
}

/// Alias em inglês para [`ErroIdempotencia`].
pub type IdempotencyError = ErroIdempotencia;

impl ErroIdempotencia {
    /// Status HTTP que o erro produz.
    pub fn status(self) -> u16 {
        match self {
            ErroIdempotencia::ChaveAusente => 428,
            ErroIdempotencia::ChaveInvalida => 400,
            ErroIdempotencia::CorpoDivergente | ErroIdempotencia::EmExecucao => 409,
        }
    }

    /// Código estável do envelope de erro.
    pub fn codigo(self) -> &'static str {
        match self {
            ErroIdempotencia::ChaveAusente => "ADM_IDEMPOTENCY_REQUIRED",
            ErroIdempotencia::ChaveInvalida => "ADM_INVALID_HEADER",
            ErroIdempotencia::CorpoDivergente => "ADM_IDEMPOTENCY_KEY_REUSED",
            ErroIdempotencia::EmExecucao => "ADM_IDEMPOTENCY_IN_PROGRESS",
        }
    }
}

/// Mapeia o erro para `(status, código)`.
pub fn mapear_erro(erro: ErroIdempotencia) -> (u16, &'static str) {
    (erro.status(), erro.codigo())
}

/// Contexto da chave: o escopo do contrato é `(chamador, método, rota-modelo, chave)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContextoIdempotencia {
    /// Serviço chamador (o BFF do portal).
    pub chamador: String,
    /// Método HTTP (`POST` ou `PUT`).
    pub metodo: String,
    /// Rota-modelo, sem os valores do caminho.
    pub rota: String,
    /// `Idempotency-Key` enviada pelo chamador.
    pub chave: String,
    /// SHA-256 do corpo canônico.
    pub body_sha256: String,
}

impl ContextoIdempotencia {
    /// Monta o contexto e calcula o hash canônico do corpo.
    pub fn novo(
        chamador: impl Into<String>,
        metodo: impl Into<String>,
        rota: impl Into<String>,
        chave: impl Into<String>,
        corpo: &str,
    ) -> Self {
        Self {
            chamador: chamador.into(),
            metodo: metodo.into(),
            rota: rota.into(),
            chave: chave.into(),
            body_sha256: hash_canonico(corpo),
        }
    }
}

/// Resultado de `begin` do registro de idempotência.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inicio {
    /// Primeira chamada (ou retomada de falha): execute a ação.
    Executar,
    /// Replay de uma ação concluída: devolva status e corpo gravados.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado, byte a byte.
        corpo: String,
    },
}

/// Resposta gravada de uma ação concluída.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaGravada {
    /// Status HTTP original.
    pub status: u16,
    /// Corpo original, byte a byte.
    pub corpo: String,
}

// ---------------------------------------------------------------------------
// JSON canônico e SHA-256 (crates auditados: serde_json e sha2)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod testes {
    use super::resumo::*;
    use super::*;

    #[test]
    fn chave_aceita_e_recusada() {
        assert!(chave_valida("abcdefghijklmnop"));
        assert!(chave_valida(&"a".repeat(64)));
        assert!(!chave_valida("curta"));
        assert!(!chave_valida(&"a".repeat(65)));
        assert!(!chave_valida("tem espaco aqui!!"));
        assert!(!chave_valida("acentuação_não_aceita"));
    }

    #[test]
    fn sha256_vetores_conhecidos() {
        assert_eq!(
            sha256_hex(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn json_canonico_ordena_chaves_e_remove_espaco() {
        let a = canonicalizar(r#"{"b":1,"a":{"d":2,"c":[3, 4]}}"#).unwrap();
        let b = canonicalizar("{\n  \"a\": {\"c\": [3,4], \"d\": 2},\n  \"b\": 1\n}").unwrap();
        assert_eq!(a, r#"{"a":{"c":[3,4],"d":2},"b":1}"#);
        assert_eq!(a, b);
        assert_eq!(
            hash_canonico(r#"{"b":1,"a":2}"#),
            hash_canonico(r#"{"a":2,"b":1}"#)
        );
    }

    #[test]
    fn json_invalido_nao_canonicaliza() {
        assert!(canonicalizar("{").is_none());
        assert!(canonicalizar("nao-json").is_none());
    }

    #[test]
    fn erro_mapeia_status_e_codigo() {
        assert_eq!(
            mapear_erro(ErroIdempotencia::ChaveAusente),
            (428, "ADM_IDEMPOTENCY_REQUIRED")
        );
        assert_eq!(
            mapear_erro(ErroIdempotencia::ChaveInvalida),
            (400, "ADM_INVALID_HEADER")
        );
        assert_eq!(
            mapear_erro(ErroIdempotencia::CorpoDivergente),
            (409, "ADM_IDEMPOTENCY_KEY_REUSED")
        );
        assert_eq!(
            mapear_erro(ErroIdempotencia::EmExecucao),
            (409, "ADM_IDEMPOTENCY_IN_PROGRESS")
        );
    }
}
