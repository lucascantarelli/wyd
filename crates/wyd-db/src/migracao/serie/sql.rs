//! Texto SQL validado: não vazio, sem marcador e sem controle de transação.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/migrate/migration/sql.md`.
//!
//! A validação é uma varredura léxica: comentários, literais entre aspas e `$tag$` são pulados,
//! e só o começo de instrução é inspecionado em busca de controle de transação. Cada família de
//! token tem o seu método em [`Varredura`]; `from_str` só monta a varredura e devolve o texto.

use std::fmt;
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
            byte if self.at_statement_start && palavra_byte(byte) => self.palavra_no_inicio(),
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
        let Some(tag_len) = dollar_tag_len(&self.bytes[self.index..]) else {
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
        while self.index < self.bytes.len() && palavra_byte(self.bytes[self.index]) {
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

/// Caractere que pode compor uma palavra SQL (palavra reservada ou nome a inspecionar).
fn palavra_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Se `bytes` começa por `$tag$`, devolve o comprimento do delimitador (incluindo os `$`).
fn dollar_tag_len(bytes: &[u8]) -> Option<usize> {
    if bytes.first() != Some(&b'$') {
        return None;
    }
    let mut index = 1;
    while index < bytes.len() && bytes[index] != b'$' {
        let byte = bytes[index];
        if index == 1 {
            if !(byte.is_ascii_alphabetic() || byte == b'_') {
                return None;
            }
        } else if !(byte.is_ascii_alphanumeric() || byte == b'_') {
            return None;
        }
        index += 1;
    }
    if index < bytes.len() && bytes[index] == b'$' {
        Some(index + 1)
    } else {
        None
    }
}

impl AsRef<str> for Sql {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Sql {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Por que um texto não pode ser executado como SQL de uma migration.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlTextError {
    /// Vazio ou só comentário/espaço.
    Empty,
    /// Um marcador `-- migrate:` reapareceu fora de comentário/literal.
    MarkerInSql,
    /// Controle de transação no começo de uma instrução.
    TransactionControl {
        /// Palavra reservada encontrada.
        keyword: &'static str,
    },
    /// Um comentário de bloco não fechou.
    UnterminatedBlockComment,
}

impl fmt::Display for SqlTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("trecho SQL vazio"),
            Self::MarkerInSql => f.write_str("marcador `-- migrate:` dentro do SQL"),
            Self::TransactionControl { keyword } => {
                write!(f, "controle de transação `{keyword}` dentro do arquivo")
            }
            Self::UnterminatedBlockComment => f.write_str("comentário de bloco não fechado"),
        }
    }
}

impl std::error::Error for SqlTextError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plain_ddl() {
        assert!("CREATE TABLE x (id INT);".parse::<Sql>().is_ok());
    }

    #[test]
    fn accepts_plpgsql_begin_end() {
        let sql =
            "CREATE FUNCTION f() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RETURN NEW; END; $$;";
        assert!(sql.parse::<Sql>().is_ok());
    }

    #[test]
    fn accepts_set_local_and_commit_in_string() {
        assert!("SET LOCAL search_path = '';".parse::<Sql>().is_ok());
        assert!("INSERT INTO x VALUES ('COMMIT');".parse::<Sql>().is_ok());
    }

    #[test]
    fn rejects_empty_and_only_comments() {
        assert_eq!("".parse::<Sql>(), Err(SqlTextError::Empty));
        assert_eq!("-- nada".parse::<Sql>(), Err(SqlTextError::Empty));
        assert_eq!("/* nada */".parse::<Sql>(), Err(SqlTextError::Empty));
    }

    #[test]
    fn rejects_transaction_control_at_statement_start() {
        assert_eq!(
            "COMMIT;".parse::<Sql>(),
            Err(SqlTextError::TransactionControl { keyword: "COMMIT" })
        );
        assert_eq!(
            "SELECT 1; begin;".parse::<Sql>(),
            Err(SqlTextError::TransactionControl { keyword: "BEGIN" })
        );
        assert_eq!(
            "SAVEPOINT s1;".parse::<Sql>(),
            Err(SqlTextError::TransactionControl {
                keyword: "SAVEPOINT"
            })
        );
    }

    #[test]
    fn does_not_match_prefix_or_inside_dollar_quote() {
        assert!("CREATE TABLE beginning (id INT);".parse::<Sql>().is_ok());
        assert!("DO $$ BEGIN COMMIT; END $$;".parse::<Sql>().is_ok());
    }

    #[test]
    fn rejects_marker_in_block_comment_but_allows_line_and_dollar_quote() {
        assert_eq!(
            "SELECT 1 /* -- migrate:up */;".parse::<Sql>(),
            Err(SqlTextError::MarkerInSql)
        );
        assert!("SELECT 1; -- migrate:up".parse::<Sql>().is_ok());
        assert!("$$ -- migrate:up $$".parse::<Sql>().is_ok());
    }
}
