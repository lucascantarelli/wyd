//! Parser dos marcadores `-- migrate:up` / `-- migrate:down`.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/migrate/migration/file.md`.

use crate::migracao::serie::sql::Sql;
use crate::migracao::serie::versao::{Slug, Versao};

/// Uma migration já parseada, ainda sem banco e sem caminho.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigracaoArquivo {
    /// Versão lida do prefixo do nome.
    pub version: Versao,
    /// Nome lógico lido do sufixo do nome.
    pub slug: Slug,
    /// SQL do marcador `-- migrate:up`.
    pub up: Sql,
    /// SQL do marcador `-- migrate:down`.
    pub down: Sql,
}

/// Transforma `(stem, conteúdo)` numa migration.
pub fn parse(stem: &str, content: &str) -> Result<MigracaoArquivo, FileError> {
    let (version, slug) = dividir_nome(stem)?;
    let (up, down) = separar_corpo(content)?.validar()?;
    Ok(MigracaoArquivo {
        version,
        slug,
        up,
        down,
    })
}

/// Separa o nome em versão e slug, exigindo `NNNN_slug` (ou `NNNN-slug`, legado).
pub(crate) fn dividir_nome(stem: &str) -> Result<(Versao, Slug), FileError> {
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
            reason: NameReason::BadVersaoDigits,
        });
    }
    if sufixo.is_empty() {
        return Err(FileError::BadName {
            stem: stem.to_owned(),
            reason: NameReason::MissingSlug,
        });
    }
    let version: Versao = prefixo.parse().map_err(FileError::BadVersao)?;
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
pub(crate) fn cabe_antes_do_up(linha: &str, numero: usize) -> Result<(), FileError> {
    if !linha.trim().is_empty() && !linha.starts_with("--") {
        return Err(FileError::HeaderNotComment { line: numero });
    }
    Ok(())
}

/// Corpo do arquivo já separado entre `up` e `down`.
pub(crate) struct Corpo {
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
pub(crate) fn separar_corpo(content: &str) -> Result<Corpo, FileError> {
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
mod errors;
pub use errors::*;
