//! Idempotência do contrato C4: chave, replay, conflito e consulta.
//!
//! A forma é a de [contrato C4](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md)
//! §2 e a da página `planejamento-1.0.0/wyd-admin/docs/roadmap/WYDADM-03.md`.
//!
//! ## Escopo desta entrega
//!
//! Aqui moram as funções **puras** que o contrato exige: validação da chave
//! (`16–64` caracteres `[A-Za-z0-9_-]`), hash SHA-256 do JSON canônico (chaves
//! ordenadas, sem espaço) e o mapeamento de erro para status e código.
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
// JSON canônico e SHA-256
// ---------------------------------------------------------------------------

/// Calcula o SHA-256 de `dados` em hexadecimal minúsculo.
pub fn sha256_hex(dados: &str) -> String {
    let digest = sha256(dados.as_bytes());
    let mut saida = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

/// Serializa `corpo` na forma canônica do contrato (chaves ordenadas, sem espaço).
///
/// Devolve `None` quando `corpo` não é JSON válido.
pub fn canonicalizar(corpo: &str) -> Option<String> {
    let valor = parse_json(corpo)?;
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

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

struct Parser {
    chars: Vec<char>,
    i: usize,
}

fn parse_json(entrada: &str) -> Option<Json> {
    let mut parser = Parser {
        chars: entrada.chars().collect(),
        i: 0,
    };
    let valor = parser.valor()?;
    parser.espacos();
    if parser.i == parser.chars.len() {
        Some(valor)
    } else {
        None
    }
}

impl Parser {
    fn espacos(&mut self) {
        while matches!(self.chars.get(self.i), Some(' ' | '\t' | '\n' | '\r')) {
            self.i += 1;
        }
    }

    fn valor(&mut self) -> Option<Json> {
        self.espacos();
        match self.chars.get(self.i)? {
            'n' => {
                self.literal("null")?;
                Some(Json::Null)
            }
            't' => {
                self.literal("true")?;
                Some(Json::Bool(true))
            }
            'f' => {
                self.literal("false")?;
                Some(Json::Bool(false))
            }
            '"' => self.texto().map(Json::Str),
            '[' => self.lista(),
            '{' => self.objeto(),
            '-' | '0'..='9' => self.numero().map(Json::Num),
            _ => None,
        }
    }

    fn literal(&mut self, alvo: &str) -> Option<()> {
        for c in alvo.chars() {
            if self.chars.get(self.i) != Some(&c) {
                return None;
            }
            self.i += 1;
        }
        Some(())
    }

    fn texto(&mut self) -> Option<String> {
        if self.chars.get(self.i) != Some(&'"') {
            return None;
        }
        self.i += 1;
        let mut saida = String::new();
        loop {
            let c = *self.chars.get(self.i)?;
            self.i += 1;
            match c {
                '"' => return Some(saida),
                '\\' => {
                    let e = *self.chars.get(self.i)?;
                    self.i += 1;
                    match e {
                        '"' => saida.push('"'),
                        '\\' => saida.push('\\'),
                        '/' => saida.push('/'),
                        'b' => saida.push('\u{8}'),
                        'f' => saida.push('\u{c}'),
                        'n' => saida.push('\n'),
                        'r' => saida.push('\r'),
                        't' => saida.push('\t'),
                        'u' => {
                            let hex: String = self.chars.get(self.i..self.i + 4)?.iter().collect();
                            self.i += 4;
                            let code = u32::from_str_radix(&hex, 16).ok()?;
                            saida.push(char::from_u32(code)?);
                        }
                        _ => return None,
                    }
                }
                _ => saida.push(c),
            }
        }
    }

    fn numero(&mut self) -> Option<String> {
        let inicio = self.i;
        while matches!(
            self.chars.get(self.i),
            Some('-' | '+' | '.' | 'e' | 'E' | '0'..='9')
        ) {
            self.i += 1;
        }
        if self.i == inicio {
            None
        } else {
            Some(self.chars[inicio..self.i].iter().collect())
        }
    }

    fn lista(&mut self) -> Option<Json> {
        self.i += 1;
        let mut itens = Vec::new();
        self.espacos();
        if self.chars.get(self.i) == Some(&']') {
            self.i += 1;
            return Some(Json::Arr(itens));
        }
        loop {
            itens.push(self.valor()?);
            self.espacos();
            match self.chars.get(self.i) {
                Some(',') => self.i += 1,
                Some(']') => {
                    self.i += 1;
                    return Some(Json::Arr(itens));
                }
                _ => return None,
            }
        }
    }

    fn objeto(&mut self) -> Option<Json> {
        self.i += 1;
        let mut pares = Vec::new();
        self.espacos();
        if self.chars.get(self.i) == Some(&'}') {
            self.i += 1;
            return Some(Json::Obj(pares));
        }
        loop {
            self.espacos();
            let chave = self.texto()?;
            self.espacos();
            if self.chars.get(self.i) != Some(&':') {
                return None;
            }
            self.i += 1;
            let valor = self.valor()?;
            pares.push((chave, valor));
            self.espacos();
            match self.chars.get(self.i) {
                Some(',') => self.i += 1,
                Some('}') => {
                    self.i += 1;
                    return Some(Json::Obj(pares));
                }
                _ => return None,
            }
        }
    }
}

fn escrever_canonico(valor: &Json, saida: &mut String) {
    match valor {
        Json::Null => saida.push_str("null"),
        Json::Bool(b) => saida.push_str(if *b { "true" } else { "false" }),
        Json::Num(n) => saida.push_str(n),
        Json::Str(s) => escrever_texto(s, saida),
        Json::Arr(itens) => {
            saida.push('[');
            for (i, item) in itens.iter().enumerate() {
                if i > 0 {
                    saida.push(',');
                }
                escrever_canonico(item, saida);
            }
            saida.push(']');
        }
        Json::Obj(pares) => {
            let mut ordenados = pares.clone();
            ordenados.sort_by(|a, b| a.0.cmp(&b.0));
            saida.push('{');
            for (i, (chave, item)) in ordenados.iter().enumerate() {
                if i > 0 {
                    saida.push(',');
                }
                escrever_texto(chave, saida);
                saida.push(':');
                escrever_canonico(item, saida);
            }
            saida.push('}');
        }
    }
}

fn escrever_texto(texto: &str, saida: &mut String) {
    saida.push('"');
    for c in texto.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(saida, "\\u{:04x}", c as u32);
            }
            c => saida.push(c),
        }
    }
    saida.push('"');
}

fn sha256(dados: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let mut mensagem = dados.to_vec();
    let bits = (dados.len() as u64).wrapping_mul(8);
    mensagem.push(0x80);
    while mensagem.len() % 64 != 56 {
        mensagem.push(0);
    }
    mensagem.extend_from_slice(&bits.to_be_bytes());

    for bloco in mensagem.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                bloco[4 * i],
                bloco[4 * i + 1],
                bloco[4 * i + 2],
                bloco[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut saida = [0u8; 32];
    for (i, palavra) in h.iter().enumerate() {
        saida[4 * i..4 * i + 4].copy_from_slice(&palavra.to_be_bytes());
    }
    saida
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
