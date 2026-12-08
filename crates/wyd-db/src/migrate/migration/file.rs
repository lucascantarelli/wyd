//! Parser dos marcadores `-- migrate:up` / `-- migrate:down`.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/migrate/migration/file.md`.

use crate::migrate::migration::sql::{Sql, SqlTextError};
use crate::migrate::migration::version::{Slug, SlugError, Version, VersionError};
use std::fmt;

/// Uma migration já parseada, ainda sem banco e sem caminho.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawMigration {
    /// Versão lida do prefixo do nome.
    pub version: Version,
    /// Nome lógico lido do sufixo do nome.
    pub slug: Slug,
    /// SQL do marcador `-- migrate:up`.
    pub up: Sql,
    /// SQL do marcador `-- migrate:down`.
    pub down: Sql,
}

/// Transforma `(stem, conteúdo)` numa migration.
pub fn parse(stem: &str, content: &str) -> Result<RawMigration, FileError> {
    let (version, slug) = dividir_nome(stem)?;
    let (up, down) = separar_corpo(content)?.validar()?;
    Ok(RawMigration {
        version,
        slug,
        up,
        down,
    })
}

/// Separa o nome em versão e slug, exigindo `NNNN_slug` (ou `NNNN-slug`, legado).
fn dividir_nome(stem: &str) -> Result<(Version, Slug), FileError> {
    let (prefixo, sufixo) = stem
        .split_once('_')
        .or_else(|| stem.split_once('-'))
        .ok_or_else(|| FileError::BadName {
            stem: stem.to_owned(),
            reason: NameReason::NoSeparator,
        })?;
    if prefixo.len() != 4 || !prefixo.bytes().all(|b| b.is_ascii_digit()) {
        return Err(FileError::BadName {
            stem: stem.to_owned(),
            reason: NameReason::BadVersionDigits,
        });
    }
    if sufixo.is_empty() {
        return Err(FileError::BadName {
            stem: stem.to_owned(),
            reason: NameReason::MissingSlug,
        });
    }
    let version: Version = prefixo.parse().map_err(FileError::BadVersion)?;
    let slug = Slug::new(sufixo).map_err(FileError::BadSlug)?;
    Ok((version, slug))
}

/// Marcador `-- migrate:*` reconhecido numa linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Marcador {
    /// `-- migrate:up`.
    Up,
    /// `-- migrate:down`.
    Down,
}

impl Marcador {
    /// Reconhece a linha como marcador; marcador sujo ou desconhecido é recusa.
    fn da_linha(linha: &str, numero: usize) -> Result<Option<Self>, FileError> {
        if !linha.trim_start().starts_with("-- migrate:") {
            return Ok(None);
        }
        if linha.chars().next().is_some_and(char::is_whitespace) {
            return Err(FileError::MarkerNotAlone { line: numero });
        }
        match linha {
            "-- migrate:up" => Ok(Some(Self::Up)),
            "-- migrate:down" => Ok(Some(Self::Down)),
            _ => Err(FileError::MarkerNotAlone { line: numero }),
        }
    }
}

/// Seção do arquivo em que a varredura está.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fase {
    /// Cabeçalho, antes do `up`.
    Cabecalho,
    /// Corpo do `up`.
    Up,
    /// Corpo do `down`.
    Down,
}

impl Fase {
    /// Avança com o marcador da linha, recusando repetição e ordem trocada.
    fn avancar(self, marcador: Marcador) -> Result<Self, FileError> {
        match (self, marcador) {
            (Self::Cabecalho, Marcador::Up) => Ok(Self::Up),
            (Self::Cabecalho, Marcador::Down) => Err(FileError::MarkerOutOfOrder),
            (Self::Up, Marcador::Down) => Ok(Self::Down),
            (Self::Up, Marcador::Up) | (Self::Down, Marcador::Up) => {
                Err(FileError::DuplicateMarker {
                    marker: "-- migrate:up",
                })
            }
            (Self::Down, Marcador::Down) => Err(FileError::DuplicateMarker {
                marker: "-- migrate:down",
            }),
        }
    }

    /// Confere a fase final: só o `down` visto fecha com os dois marcadores.
    fn concluida(self) -> Result<(), FileError> {
        match self {
            Self::Cabecalho => Err(FileError::MissingUp),
            Self::Up => Err(FileError::MissingDown),
            Self::Down => Ok(()),
        }
    }
}

/// Antes do `up` só cabe linha vazia ou comentário.
fn cabe_antes_do_up(linha: &str, numero: usize) -> Result<(), FileError> {
    if !linha.trim().is_empty() && !linha.starts_with("--") {
        return Err(FileError::HeaderNotComment { line: numero });
    }
    Ok(())
}

/// Corpo do arquivo já separado entre `up` e `down`.
struct Corpo {
    /// Linhas entre `-- migrate:up` e `-- migrate:down`.
    up: String,
    /// Linhas depois de `-- migrate:down`.
    down: String,
}

impl Corpo {
    /// Exige SQL nas duas partes e converte cada uma.
    fn validar(self) -> Result<(Sql, Sql), FileError> {
        if self.up.trim().is_empty() {
            return Err(FileError::EmptySql { part: "up" });
        }
        if self.down.trim().is_empty() {
            return Err(FileError::EmptySql { part: "down" });
        }
        let up = self
            .up
            .parse::<Sql>()
            .map_err(|source| FileError::Sql { part: "up", source })?;
        let down = self.down.parse::<Sql>().map_err(|source| FileError::Sql {
            part: "down",
            source,
        })?;
        Ok((up, down))
    }
}

/// Varre as linhas e distribui cada uma entre cabeçalho, `up` e `down`.
fn separar_corpo(content: &str) -> Result<Corpo, FileError> {
    let mut corpo = Corpo {
        up: String::new(),
        down: String::new(),
    };
    let mut fase = Fase::Cabecalho;

    for (index, raw_line) in content.split_inclusive('\n').enumerate() {
        let numero = index + 1;
        let linha = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let linha = linha.strip_suffix('\r').unwrap_or(linha);

        if let Some(marcador) = Marcador::da_linha(linha, numero)? {
            fase = fase.avancar(marcador)?;
            continue;
        }
        match fase {
            Fase::Cabecalho => cabe_antes_do_up(linha, numero)?,
            Fase::Up => corpo.up.push_str(raw_line),
            Fase::Down => corpo.down.push_str(raw_line),
        }
    }

    fase.concluida()?;
    Ok(corpo)
}

/// Por que um arquivo não entrou na série.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// O nome do arquivo não segue `NNNN_slug`.
    BadName {
        /// Nome sem a extensão `.sql`.
        stem: String,
        /// Regra do nome que falhou.
        reason: NameReason,
    },
    /// Falta o marcador `-- migrate:up`.
    MissingUp,
    /// Falta o marcador `-- migrate:down`.
    MissingDown,
    /// Os marcadores aparecem fora da ordem `up` → `down`.
    MarkerOutOfOrder,
    /// O mesmo marcador aparece duas vezes.
    DuplicateMarker {
        /// Marcador repetido.
        marker: &'static str,
    },
    /// Um marcador não está sozinho na linha.
    MarkerNotAlone {
        /// Linha do arquivo onde o marcador apareceu.
        line: usize,
    },
    /// Há instrução fora de comentário antes do primeiro `up`.
    HeaderNotComment {
        /// Linha do arquivo onde a instrução apareceu.
        line: usize,
    },
    /// O corpo de uma das partes está vazio.
    EmptySql {
        /// Parte vazia: `up` ou `down`.
        part: &'static str,
    },
    /// O corpo não passou na validação de SQL.
    Sql {
        /// Parte inválida: `up` ou `down`.
        part: &'static str,
        /// Erro devolvido pelo parser de SQL.
        source: SqlTextError,
    },
    /// O prefixo não é uma versão válida.
    BadVersion(VersionError),
    /// O sufixo não é um slug válido.
    BadSlug(SlugError),
}

/// A parte do nome que não segue `NNNN_slug`.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameReason {
    /// Não há separador entre versão e slug.
    NoSeparator,
    /// O prefixo não tem exatamente quatro dígitos.
    BadVersionDigits,
    /// O sufixo depois do separador está vazio.
    MissingSlug,
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName { stem, reason } => write!(f, "nome inválido {stem:?}: {reason:?}"),
            Self::MissingUp => f.write_str("falta `-- migrate:up`"),
            Self::MissingDown => f.write_str("falta `-- migrate:down`"),
            Self::MarkerOutOfOrder => f.write_str("marcadores fora de ordem"),
            Self::DuplicateMarker { marker } => write!(f, "marcador duplicado {marker}"),
            Self::MarkerNotAlone { line } => write!(f, "marcador não está sozinho na linha {line}"),
            Self::HeaderNotComment { line } => {
                write!(f, "instrução antes do `up` na linha {line}")
            }
            Self::EmptySql { part } => write!(f, "corpo `{part}` vazio"),
            Self::Sql { part, source } => write!(f, "corpo `{part}`: {source}"),
            Self::BadVersion(source) => write!(f, "versão inválida: {source}"),
            Self::BadSlug(source) => write!(f, "slug inválido: {source}"),
        }
    }
}

impl std::error::Error for FileError {}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: &str =
        "-- header\n\n-- migrate:up\nCREATE TABLE x (id INT);\n-- migrate:down\nDROP TABLE x;\n";

    #[test]
    fn parses_minimal_file() {
        let raw = parse("0001_bootstrap", OK).expect("migration");
        assert_eq!(raw.version.get(), 1);
        assert_eq!(raw.slug.as_str(), "bootstrap");
        assert_eq!(raw.up.as_ref(), "CREATE TABLE x (id INT);\n");
        assert_eq!(raw.down.as_ref(), "DROP TABLE x;\n");

        let legado = parse("0001-bootstrap", OK).expect("migration com separador legado");
        assert_eq!(legado.version.get(), 1);
        assert_eq!(legado.slug.as_str(), "bootstrap");
    }

    #[test]
    fn strips_nothing_from_body() {
        let content = "-- migrate:up\n\nSELECT 1;\n\n-- migrate:down\n\nSELECT 2;\n\n";
        let raw = parse("0001_x", content).expect("migration");
        assert_eq!(raw.up.as_ref(), "\nSELECT 1;\n\n");
        assert_eq!(raw.down.as_ref(), "\nSELECT 2;\n\n");
    }

    #[test]
    fn rejects_missing_markers() {
        assert_eq!(parse("0001_x", "-- header\n"), Err(FileError::MissingUp));
        assert_eq!(
            parse("0001_x", "-- migrate:down\nDROP TABLE x;"),
            Err(FileError::MarkerOutOfOrder)
        );
        assert_eq!(
            parse("0001_x", "-- migrate:up\nCREATE TABLE x (id INT);"),
            Err(FileError::MissingDown)
        );
    }

    #[test]
    fn rejects_order_and_duplicates() {
        assert_eq!(
            parse("0001_x", "-- migrate:down\n-- migrate:up\nSELECT 1;"),
            Err(FileError::MarkerOutOfOrder)
        );
        assert_eq!(
            parse(
                "0001_x",
                "-- migrate:up\nSELECT 1;\n-- migrate:up\nSELECT 2;\n-- migrate:down\nSELECT 3;"
            ),
            Err(FileError::DuplicateMarker {
                marker: "-- migrate:up"
            })
        );
    }

    #[test]
    fn rejects_indented_marker_and_sql_in_header() {
        assert_eq!(
            parse(
                "0001_x",
                "  -- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 2;"
            ),
            Err(FileError::MarkerNotAlone { line: 1 })
        );
        assert_eq!(
            parse(
                "0001_x",
                "SELECT 1;\n-- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 2;"
            ),
            Err(FileError::HeaderNotComment { line: 1 })
        );
    }

    #[test]
    fn rejects_empty_down() {
        assert_eq!(
            parse("0001_x", "-- migrate:up\nSELECT 1;\n-- migrate:down\n\n"),
            Err(FileError::EmptySql { part: "down" })
        );
    }

    #[test]
    fn rejects_bad_stem() {
        for (stem, reason) in [
            ("1_bootstrap", NameReason::BadVersionDigits),
            ("00001_x", NameReason::BadVersionDigits),
            ("0001", NameReason::NoSeparator),
        ] {
            assert!(matches!(
                parse(stem, OK),
                Err(FileError::BadName { reason: actual, .. }) if actual == reason
            ));
        }
    }

    #[test]
    fn maps_sql_error_to_part() {
        assert!(matches!(
            parse(
                "0001_x",
                "-- migrate:up\nCOMMIT;\n-- migrate:down\nSELECT 1;"
            ),
            Err(FileError::Sql { part: "up", .. })
        ));
    }
}
