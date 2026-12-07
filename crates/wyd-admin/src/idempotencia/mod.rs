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
//! O [`RegistroIdempotencia`] é uma **implementação de referência em memória**,
//! usada por teste unitário e de contrato para provar replay, conflito e
//! retomada de falha. A persistência real é `ops.idempotency_record` (migração
//! `0033`), escrita e fechada na mesma transação da ação. Esse nível depende do
//! módulo `banco`, que ainda não existe: a rota `GET /actions/{key}` só devolve
//! o corpo gravado quando recebe um registrador com a consulta; o processo em
//! produção continua sem banco e esse caminho está **pendente de banco**.
//!
//! Nada aqui finge durabilidade: o registro em memória não sobrevive ao
//! processo e não substitui a tabela.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// Tamanho mínimo da `Idempotency-Key`, em caracteres.
pub const CHAVE_MIN: usize = 16;
/// Tamanho máximo da `Idempotency-Key`, em caracteres.
pub const CHAVE_MAX: usize = 64;

/// Verdadeiro quando `chave` tem `16–64` caracteres `[A-Za-z0-9_-]`.
pub fn chave_valida(chave: &str) -> bool {
    let n = chave.chars().count();
    (CHAVE_MIN..=CHAVE_MAX).contains(&n)
        && chave
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Alias em inglês para [`chave_valida`].
pub fn validar_chave(chave: &str) -> bool {
    chave_valida(chave)
}

/// Alias em inglês para [`chave_valida`].
pub fn key_valida(chave: &str) -> bool {
    chave_valida(chave)
}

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

/// Estado de um registro de idempotência.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Estado {
    EmProgresso,
    Concluida { status: u16, corpo: String },
    Falha,
}

/// Resultado de [`RegistroIdempotencia::begin`].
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

#[derive(Debug, Clone)]
struct Registro {
    body_sha256: String,
    estado: Estado,
}

/// Chave de escopo do contrato: `(chamador, método, rota-modelo, chave)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Escopo {
    chamador: String,
    metodo: String,
    rota: String,
    chave: String,
}

impl From<&ContextoIdempotencia> for Escopo {
    fn from(ctx: &ContextoIdempotencia) -> Self {
        Self {
            chamador: ctx.chamador.clone(),
            metodo: ctx.metodo.clone(),
            rota: ctx.rota.clone(),
            chave: ctx.chave.clone(),
        }
    }
}

/// Registro de idempotência em memória — **referência para teste**.
///
/// Produção usa `ops.idempotency_record` (`0033`); este tipo não é durável e
/// existe para provar o comportamento do contrato sem banco.
#[derive(Debug, Default)]
pub struct RegistroIdempotencia {
    registros: HashMap<Escopo, Registro>,
}

impl RegistroIdempotencia {
    /// Cria um registro vazio.
    pub fn novo() -> Self {
        Self::default()
    }

    /// Reserva a chave e decide entre executar ou devolver o replay.
    ///
    /// - chave vazia → [`ErroIdempotencia::ChaveAusente`];
    /// - chave fora do formato → [`ErroIdempotencia::ChaveInvalida`];
    /// - mesma chave e mesmo corpo concluída → [`Inicio::Replay`];
    /// - mesma chave e corpo diferente → [`ErroIdempotencia::CorpoDivergente`];
    /// - mesma chave em execução → [`ErroIdempotencia::EmExecucao`];
    /// - mesma chave após falha → [`Inicio::Executar`] (reusa a linha).
    pub fn begin(&mut self, ctx: &ContextoIdempotencia) -> Result<Inicio, ErroIdempotencia> {
        if ctx.chave.is_empty() {
            return Err(ErroIdempotencia::ChaveAusente);
        }
        if !chave_valida(&ctx.chave) {
            return Err(ErroIdempotencia::ChaveInvalida);
        }
        let escopo = Escopo::from(ctx);
        match self.registros.get(&escopo) {
            None => {
                self.registros.insert(
                    escopo.clone(),
                    Registro {
                        body_sha256: ctx.body_sha256.clone(),
                        estado: Estado::EmProgresso,
                    },
                );
                Ok(Inicio::Executar)
            }
            Some(registro) if registro.body_sha256 != ctx.body_sha256 => {
                Err(ErroIdempotencia::CorpoDivergente)
            }
            Some(registro) => match &registro.estado {
                Estado::EmProgresso => Err(ErroIdempotencia::EmExecucao),
                Estado::Concluida { status, corpo } => Ok(Inicio::Replay {
                    status: *status,
                    corpo: corpo.clone(),
                }),
                Estado::Falha => {
                    if let Some(r) = self.registros.get_mut(&escopo) {
                        r.estado = Estado::EmProgresso;
                    }
                    Ok(Inicio::Executar)
                }
            },
        }
    }

    /// Fecha a chave como concluída, guardando status e corpo originais.
    pub fn complete(
        &mut self,
        ctx: &ContextoIdempotencia,
        status: u16,
        corpo: impl Into<String>,
    ) -> Result<(), ErroIdempotencia> {
        let escopo = Escopo::from(ctx);
        let registro = self
            .registros
            .get_mut(&escopo)
            .ok_or(ErroIdempotencia::ChaveAusente)?;
        registro.estado = Estado::Concluida {
            status,
            corpo: corpo.into(),
        };
        Ok(())
    }

    /// Fecha a chave como falha; a mesma chave pode ser repetida depois.
    pub fn fail(&mut self, ctx: &ContextoIdempotencia) -> Result<(), ErroIdempotencia> {
        let escopo = Escopo::from(ctx);
        let registro = self
            .registros
            .get_mut(&escopo)
            .ok_or(ErroIdempotencia::ChaveAusente)?;
        registro.estado = Estado::Falha;
        Ok(())
    }

    /// Consulta o corpo gravado pela chave, sem exigir o restante do escopo.
    ///
    /// Usada por `GET /actions/{key}`; com escopo completo, prefira
    /// [`RegistroIdempotencia::consultar`].
    pub fn consultar_por_chave(&self, chave: &str) -> Option<RespostaGravada> {
        self.registros.iter().find_map(|(ctx, registro)| {
            if ctx.chave != chave {
                return None;
            }
            match &registro.estado {
                Estado::Concluida { status, corpo } => Some(RespostaGravada {
                    status: *status,
                    corpo: corpo.clone(),
                }),
                _ => None,
            }
        })
    }

    /// Consulta o corpo gravado de uma ação concluída.
    pub fn consultar(&self, ctx: &ContextoIdempotencia) -> Option<RespostaGravada> {
        match &self.registros.get(&Escopo::from(ctx))?.estado {
            Estado::Concluida { status, corpo } => Some(RespostaGravada {
                status: *status,
                corpo: corpo.clone(),
            }),
            _ => None,
        }
    }
}

/// Alias em inglês para [`RegistroIdempotencia`].
pub type IdempotencyStore = RegistroIdempotencia;

// ---------------------------------------------------------------------------
// JSON canônico e SHA-256 (crates auditados: serde_json e sha2)
// ---------------------------------------------------------------------------

/// Calcula o SHA-256 de `dados` em hexadecimal minúsculo.
pub fn sha256_hex(dados: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(dados.as_bytes());
    let digest = hasher.finalize();
    let mut saida = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

/// Serializa `corpo` na forma canônica do contrato (chaves ordenadas, sem espaço).
///
/// Usa `serde_json` para ler o JSON e ordena as chaves de cada objeto; a
/// serialização de texto e de número é a do próprio `serde_json` (com
/// `float_roundtrip`). Devolve `None` quando `corpo` não é JSON válido.
pub fn canonicalizar(corpo: &str) -> Option<String> {
    let valor: Value = serde_json::from_str(corpo).ok()?;
    let mut saida = String::with_capacity(corpo.len());
    escrever_canonico(&valor, &mut saida);
    Some(saida)
}

/// Alias em inglês para [`canonicalizar`].
pub fn canonical_json(corpo: &str) -> Option<String> {
    canonicalizar(corpo)
}

/// SHA-256 do JSON canônico; se o corpo não for JSON, usa o texto sem espaços nas pontas.
pub fn hash_canonico(corpo: &str) -> String {
    match canonicalizar(corpo) {
        Some(canonico) => sha256_hex(&canonico),
        None => sha256_hex(corpo.trim()),
    }
}

/// Alias em inglês para [`hash_canonico`].
pub fn canonical_hash(corpo: &str) -> String {
    hash_canonico(corpo)
}

fn escrever_canonico(valor: &Value, saida: &mut String) {
    match valor {
        Value::Null => saida.push_str("null"),
        Value::Bool(b) => saida.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => saida.push_str(&n.to_string()),
        Value::String(s) => {
            let texto = serde_json::to_string(s).expect("string JSON sempre serializável");
            saida.push_str(&texto);
        }
        Value::Array(itens) => {
            saida.push('[');
            for (i, item) in itens.iter().enumerate() {
                if i > 0 {
                    saida.push(',');
                }
                escrever_canonico(item, saida);
            }
            saida.push(']');
        }
        Value::Object(mapa) => {
            let mut chaves: Vec<&String> = mapa.keys().collect();
            chaves.sort();
            saida.push('{');
            for (i, chave) in chaves.iter().enumerate() {
                if i > 0 {
                    saida.push(',');
                }
                let nome = serde_json::to_string(chave).expect("chave JSON sempre serializável");
                saida.push_str(&nome);
                saida.push(':');
                if let Some(item) = mapa.get(*chave) {
                    escrever_canonico(item, saida);
                }
            }
            saida.push('}');
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ctx(chave: &str, corpo: &str) -> ContextoIdempotencia {
        ContextoIdempotencia::novo(
            "portal",
            "POST",
            "/accounts/{id}/wallet-adjustments",
            chave,
            corpo,
        )
    }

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

    #[test]
    fn replay_devolve_corpo_gravado() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-teste-0001", r#"{"a":1}"#);
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        registro.complete(&c, 200, r#"{"ok":true}"#).unwrap();
        assert_eq!(
            registro.begin(&c),
            Ok(Inicio::Replay {
                status: 200,
                corpo: r#"{"ok":true}"#.to_string()
            })
        );
        assert_eq!(
            registro.consultar(&c),
            Some(RespostaGravada {
                status: 200,
                corpo: r#"{"ok":true}"#.to_string()
            })
        );
    }

    #[test]
    fn corpo_diferente_e_conflito() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-teste-0002", r#"{"a":1}"#);
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        let outro = ctx("chave-de-teste-0002", r#"{"a":2}"#);
        assert_eq!(
            registro.begin(&outro),
            Err(ErroIdempotencia::CorpoDivergente)
        );
    }

    #[test]
    fn em_execucao_e_conflito() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-teste-0003", r#"{"a":1}"#);
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        assert_eq!(registro.begin(&c), Err(ErroIdempotencia::EmExecucao));
    }

    #[test]
    fn falha_permite_repetir() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-teste-0004", r#"{"a":1}"#);
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        registro.fail(&c).unwrap();
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
    }

    #[test]
    fn chave_ausente_e_invalida() {
        let mut registro = RegistroIdempotencia::novo();
        let vazio = ctx("", "{}");
        assert_eq!(registro.begin(&vazio), Err(ErroIdempotencia::ChaveAusente));
        let curta = ctx("curta", "{}");
        assert_eq!(registro.begin(&curta), Err(ErroIdempotencia::ChaveInvalida));
    }
}
