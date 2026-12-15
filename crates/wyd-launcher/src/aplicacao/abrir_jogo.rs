//! Caso de uso de abertura do cliente (`WYD.exe`) sobre as portas de arquivo e processo.
//!
//! O launcher não executa nada às cegas: [`planejar`] confere que o executável existe
//! **dentro** da pasta do jogo e que o nome é um arquivo simples, sem separador nem `..`;
//! [`abrir`] só inicia o processo com o diretório de trabalho na pasta do jogo, que é o que o
//! cliente espera para achar `Config.bin`, `serverlist.bin` e `sn.bin`.
//!
//! Regras:
//!
//! 1. **Fail-closed.** Executável ausente ou nome fora da pasta do jogo é erro; o launcher não
//!    tenta "o próximo exe".
//! 2. **Nada de shell.** O processo é criado pela porta [`Processo`], com argumentos explícitos;
//!    não há interpolação de string de comando.
//! 3. **Caminho do jogo é do jogador.** A pasta vem da janela/CLI, nunca de conteúdo baixado.
//!
//! Este módulo não chama `std::fs` nem `std::process`; recebe [`Arquivo`] e [`Processo`].

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::porta::arquivo::Arquivo;
use crate::porta::processo::Processo;

/// Nome do executável do cliente na pasta do jogo.
pub const EXE_PADRAO: &str = "WYD.exe";

/// Recusas ao abrir o cliente.
#[derive(Debug)]
pub enum JogoError {
    /// Nome de executável com separador, `..` ou vazio.
    NomeInvalido(String),
    /// Executável não existe na pasta do jogo.
    Ausente(PathBuf),
    /// Falha ao criar o processo.
    Io(io::Error),
}

impl fmt::Display for JogoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NomeInvalido(nome) => write!(
                f,
                "executável `{nome}` recusado: informe só o nome do arquivo na pasta do jogo"
            ),
            Self::Ausente(caminho) => write!(
                f,
                "cliente não encontrado: {} (instale o cliente nessa pasta)",
                caminho.display()
            ),
            Self::Io(e) => write!(f, "não foi possível abrir o cliente: {e}"),
        }
    }
}

impl std::error::Error for JogoError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

/// Tudo que a abertura precisa, já validado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plano {
    pub(crate) dir: PathBuf,
    pub(crate) exe: PathBuf,
    pub(crate) extras: Vec<String>,
}

impl Plano {
    /// Pasta do jogo.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Caminho absoluto do executável.
    #[must_use]
    pub fn exe(&self) -> &Path {
        &self.exe
    }

    /// Argumentos extras passados ao cliente.
    #[must_use]
    pub fn extras(&self) -> &[String] {
        &self.extras
    }
}

/// Relatório de uma abertura bem-sucedida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aberto {
    /// PID do processo criado.
    pub pid: u32,
    /// Executável iniciado.
    pub exe: PathBuf,
    /// Pasta de trabalho usada.
    pub dir: PathBuf,
}

/// Confere o executável e monta o plano, sem iniciar nada.
pub fn planejar(
    arquivo: &dyn Arquivo,
    dir: &Path,
    exe: &str,
    extras: &[String],
) -> Result<Plano, JogoError> {
    let nome = exe.trim();
    if nome.is_empty()
        || nome.contains('/')
        || nome.contains('\\')
        || nome == ".."
        || nome.contains("..")
        || Path::new(nome).is_absolute()
    {
        return Err(JogoError::NomeInvalido(exe.to_string()));
    }
    let caminho = dir.join(nome);
    if !arquivo.eh_arquivo(&caminho) {
        return Err(JogoError::Ausente(caminho));
    }
    Ok(Plano {
        dir: dir.to_path_buf(),
        exe: caminho,
        extras: extras.to_vec(),
    })
}

/// Inicia o cliente do plano já verificado pela porta de processo.
pub fn abrir(processo: &dyn Processo, plano: &Plano) -> Result<Aberto, JogoError> {
    let pid = processo
        .iniciar(&plano.exe, &plano.extras, &plano.dir)
        .map_err(JogoError::Io)?;
    Ok(Aberto {
        pid,
        exe: plano.exe.clone(),
        dir: plano.dir.clone(),
    })
}

/// Caminho completo usado pela janela: planejar → abrir.
pub fn iniciar(
    arquivo: &dyn Arquivo,
    processo: &dyn Processo,
    dir: &Path,
    exe: &str,
    extras: &[String],
) -> Result<Aberto, JogoError> {
    let plano = planejar(arquivo, dir, exe, extras)?;
    abrir(processo, &plano)
}
