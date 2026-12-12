//! Texto SQL validado: não vazio, sem marcador e sem controle de transação.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/migrate/migration/sql.md`.
//!
//! A validação é uma varredura léxica: comentários, literais entre aspas e `$tag$` são pulados,
//! e só o começo de instrução é inspecionado em busca de controle de transação. Cada família de
//! token tem o seu método em `Varredura`; `from_str` só monta a varredura e devolve o texto.

use std::str::FromStr;

/// Trecho já validado. Campo privado: só `FromStr` constrói.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sql(String);

impl FromStr for Sql {
    type Err = SqlTextError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Varredura::new(raw).validar()?;
        Ok(Self(raw.to_owned()))
    }
}

/// Varredura léxica do texto: reconhece comentários, literais, `$tag$` e o começo de instrução.
///
/// A `Sql` só existe depois que a varredura inteira passa: um marcador no meio do texto reprova a
/// entrada mesmo que o resto esteja certo.
struct Varredura<'a> {
    raw: &'a str,
    bytes: &'a [u8],
    index: usize,
    at_statement_start: bool,
    saw_code: bool,
}

impl<'a> Varredura<'a> {
    fn new(raw: &'a str) -> Self {
        Self {
            raw,
            bytes: raw.as_bytes(),
            index: 0,
            at_statement_start: true,
            saw_code: false,
        }
    }

    /// Percorre o texto inteiro; vazio ou só comentário/espaço é `Empty`.
    fn validar(mut self) -> Result<(), SqlTextError> {
        if self.raw.trim().is_empty() {
            return Err(SqlTextError::Empty);
        }
        while self.index < self.bytes.len() {
            self.proximo_token()?;
        }
        if !self.saw_code {
            return Err(SqlTextError::Empty);
        }
        Ok(())
    }

    /// Consome um token; é a única porta de avanço usada por [`Self::validar`].
    fn proximo_token(&mut self) -> Result<(), SqlTextError> {
        match self.bytes[self.index] {
            b'-' if self.seguinte() == Some(b'-') => {
                self.comentario_de_linha();
                Ok(())
            }
            b'/' if self.seguinte() == Some(b'*') => self.comentario_de_bloco(),
            b'\'' => {
                self.literal_entre_aspas();
                Ok(())
            }
            b'$' => {
                self.cifrao();
                Ok(())
            }
            b';' => {
                self.fim_de_instrucao();
                Ok(())
            }
            byte if byte.is_ascii_whitespace() => {
                self.index += 1;
                Ok(())
            }
            byte if self.at_statement_start && helpers::palavra_byte(byte) => {
                self.palavra_no_inicio()
            }
            _ if self.at_statement_start => {
                self.saw_code = true;
                self.at_statement_start = false;
                self.index += 1;
                Ok(())
            }
            _ => {
                self.saw_code = true;
                self.at_statement_start = false;
                self.index += 1;
                Ok(())
            }
        }
    }

    fn seguinte(&self) -> Option<u8> {
        self.bytes.get(self.index + 1).copied()
    }

    /// `--` até o fim da linha; o `\n` fica para o próximo token.
    fn comentario_de_linha(&mut self) {
        self.index += 2;
        while self.index < self.bytes.len() && self.bytes[self.index] != b'\n' {
            self.index += 1;
        }
    }

    /// `/* … */` com aninhamento; um `-- migrate:` aqui dentro reprova, e não fechar reprova.
    fn comentario_de_bloco(&mut self) -> Result<(), SqlTextError> {
        let mut profundidade = 1_usize;
        self.index += 2;
        while self.index < self.bytes.len() && profundidade > 0 {
            if self.raw[self.index..].starts_with("-- migrate:") {
                return Err(SqlTextError::MarkerInSql);
            }
            if self.bytes[self.index] == b'/' && self.seguinte() == Some(b'*') {
                profundidade += 1;
                self.index += 2;
            } else if self.bytes[self.index] == b'*' && self.seguinte() == Some(b'/') {
                profundidade -= 1;
                self.index += 2;
            } else {
                self.index += 1;
            }
        }
        if profundidade != 0 {
            return Err(SqlTextError::UnterminatedBlockComment);
        }
        Ok(())
    }

    /// `'…'`, com `''` como aspas escapada; literal sem fechar consome até o fim sem erro.
    fn literal_entre_aspas(&mut self) {
        self.saw_code = true;
        self.at_statement_start = false;
        self.index += 1;
        while self.index < self.bytes.len() {
            if self.bytes[self.index] == b'\'' {
                if self.bytes.get(self.index + 1) == Some(&b'\'') {
                    self.index += 2;
                } else {
                    self.index += 1;
                    break;
                }
            } else {
                self.index += 1;
            }
        }
    }

    /// `$tag$…$tag$` é literal; um `$` solto é só código e segue a varredura.
    fn cifrao(&mut self) {
        let Some(tag_len) = helpers::dollar_tag_len(&self.bytes[self.index..]) else {
            self.saw_code = true;
            self.at_statement_start = false;
            self.index += 1;
            return;
        };
        self.saw_code = true;
        self.at_statement_start = false;
        let tag = &self.raw[self.index..self.index + tag_len];
        self.index += tag_len;
        while self.index < self.bytes.len() {
            if self.bytes[self.index] == b'$' && self.raw[self.index..].starts_with(tag) {
                self.index += tag.len();
                break;
            }
            self.index += 1;
        }
    }

    /// `;` fecha a instrução e rearma a inspeção de começo.
    fn fim_de_instrucao(&mut self) {
        self.saw_code = true;
        self.at_statement_start = true;
        self.index += 1;
    }

    /// Primeira palavra da instrução: `BEGIN`/`COMMIT`/`ROLLBACK`/`SAVEPOINT` reprovam.
    ///
    /// A comparação é pela palavra inteira: `beginning` não é `BEGIN`.
    fn palavra_no_inicio(&mut self) -> Result<(), SqlTextError> {
        self.saw_code = true;
        let inicio = self.index;
        while self.index < self.bytes.len() && helpers::palavra_byte(self.bytes[self.index]) {
            self.index += 1;
        }
        let palavra = self.raw[inicio..self.index].to_ascii_lowercase();
        match palavra.as_str() {
            "begin" => return Err(SqlTextError::TransactionControl { keyword: "BEGIN" }),
            "commit" => return Err(SqlTextError::TransactionControl { keyword: "COMMIT" }),
            "rollback" => {
                return Err(SqlTextError::TransactionControl {
                    keyword: "ROLLBACK",
                })
            }
            "savepoint" => {
                return Err(SqlTextError::TransactionControl {
                    keyword: "SAVEPOINT",
                })
            }
            _ => {}
        }
        self.at_statement_start = false;
        Ok(())
    }
}

mod helpers;
pub use helpers::*;
