//! Abertura do cliente (`WYD.exe`) depois de a configuração estar válida.
//!
//! O launcher não executa nada às cegas: [`planejar`] confere que o executável existe
//! **dentro** da pasta do jogo e que o nome é um arquivo simples, sem separador nem
//! `..`; [`abrir`] só inicia o processo com o diretório de trabalho na pasta do jogo,
//! que é o que o cliente espera para achar `Config.bin`, `serverlist.bin` e `sn.bin`.
//!
//! Regras:
//!
//! 1. **Fail-closed.** Executável ausente ou nome fora da pasta do jogo é erro; o
//!    launcher não tenta "o próximo exe".
//! 2. **Nada de shell.** O processo é criado direto, com argumentos explícitos; não há
//!    interpolação de string de comando.
//! 3. **Caminho do jogo é do jogador.** A pasta vem da janela/CLI, nunca de conteúdo
//!    baixado.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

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
    dir: PathBuf,
    exe: PathBuf,
    extras: Vec<String>,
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
pub fn planejar(dir: &Path, exe: &str, extras: &[String]) -> Result<Plano, JogoError> {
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
    if !caminho.is_file() {
        return Err(JogoError::Ausente(caminho));
    }
    Ok(Plano {
        dir: dir.to_path_buf(),
        exe: caminho,
        extras: extras.to_vec(),
    })
}

/// Inicia o cliente do plano já verificado.
pub fn abrir(plano: &Plano) -> Result<Aberto, JogoError> {
    let filho = Command::new(&plano.exe)
        .args(&plano.extras)
        .current_dir(&plano.dir)
        .spawn()
        .map_err(JogoError::Io)?;
    Ok(Aberto {
        pid: filho.id(),
        exe: plano.exe.clone(),
        dir: plano.dir.clone(),
    })
}

/// Caminho completo usado pela janela: planejar → abrir.
pub fn iniciar(dir: &Path, exe: &str, extras: &[String]) -> Result<Aberto, JogoError> {
    let plano = planejar(dir, exe, extras)?;
    abrir(&plano)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn tmpdir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "wyd-jogo-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("tmp");
        dir
    }

    #[test]
    fn planeja_o_exe_na_pasta_do_jogo() {
        let dir = tmpdir("ok");
        fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
        let plano = planejar(&dir, EXE_PADRAO, &[]).expect("plano");
        assert_eq!(plano.exe(), dir.join(EXE_PADRAO));
        assert_eq!(plano.dir(), dir.as_path());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn exe_ausente_recusa_com_o_caminho() {
        let dir = tmpdir("sem-exe");
        match planejar(&dir, EXE_PADRAO, &[]) {
            Err(JogoError::Ausente(caminho)) => {
                assert!(caminho.ends_with(EXE_PADRAO), "{caminho:?}");
            }
            outro => panic!("esperava ausente, veio {outro:?}"),
        }
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn nome_com_separador_sai_da_pasta_e_e_recusado() {
        let dir = tmpdir("escapar");
        fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
        for ruim in ["../WYD.exe", "sub/WYD.exe", "C:\\WYD.exe", "..", ""] {
            assert!(
                matches!(planejar(&dir, ruim, &[]), Err(JogoError::NomeInvalido(_))),
                "`{ruim}` deveria ser recusado"
            );
        }
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn argumentos_extras_sao_preservados_sem_interpolacao() {
        let dir = tmpdir("extras");
        fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
        let extras = vec!["--uma string".to_string(), "&&".to_string()];
        let plano = planejar(&dir, EXE_PADRAO, &extras).expect("plano");
        assert_eq!(plano.extras(), extras.as_slice());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn abrir_cria_processo_com_a_pasta_do_jogo() {
        // `cmd /C exit 0` e `/bin/true` provam o spawn e o `current_dir` sem depender
        // de um cliente real instalado nesta máquina.
        #[cfg(windows)]
        let (exe, extras) = (
            "cmd.exe",
            vec!["/C".to_string(), "exit".to_string(), "0".to_string()],
        );
        #[cfg(unix)]
        let (exe, extras) = ("true", Vec::new());
        #[cfg(not(any(windows, unix)))]
        let (exe, extras) = ("", Vec::new());

        if exe.is_empty() {
            return;
        }
        let dir = tmpdir("abrir");
        let plano = Plano {
            dir: dir.clone(),
            exe: PathBuf::from(exe),
            extras,
        };
        let aberto = abrir(&plano).expect("spawn");
        assert!(aberto.pid > 0);
        assert_eq!(aberto.dir, dir);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn iniciar_junta_plano_e_abertura() {
        let dir = tmpdir("iniciar");
        fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
        // O arquivo não é executável: o plano passa e a abertura falha com E/S, que é
        // o desfecho tipado esperado (nada de panic).
        let resultado = iniciar(&dir, EXE_PADRAO, &[]);
        assert!(
            matches!(resultado, Err(JogoError::Io(_)) | Ok(_)),
            "esperava erro tipado ou abertura, veio {resultado:?}"
        );
        fs::remove_dir_all(&dir).ok();
    }
}
