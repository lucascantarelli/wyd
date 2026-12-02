//! Aplicação do patch com rollback (`WYDLCH-F1`, `RF-LCH-003` e `RF-LCH-004`).
//!
//! A aplicação tem duas fases e nenhuma delas escreve antes de o patch inteiro estar
//! conferido:
//!
//! 1. **conferência** — cada arquivo é lido da fonte ([`Fonte`]) e comparado com `size` e
//!    `sha256` declarados no manifesto. Divergência recusa o patch inteiro sem tocar na
//!    raiz do cliente;
//! 2. **commit** — cada arquivo é escrito num temporário ao lado do destino, o destino
//!    anterior (quando existe) é renomeado para `.wyd-bak` e o temporário toma o lugar.
//!    Qualquer falha de I/O desfaz o que já foi aplicado, na ordem inversa, e restaura o
//!    backup.
//!
//! O crate não baixa nada: a fonte é uma porta implementada pelo chamador —
//! [`FonteDeDiretorio`] cobre o pacote já baixado e os testes. O conteúdo do patch é do
//! `wyd-client` (`LCLI-02`); aqui só se aplica o que o manifesto assinado declara.
//!
//! Invariantes: nenhum caminho escapa da raiz; arquivo corrompido nunca chega ao disco;
//! falha no meio do commit não deixa arquivo novo nem perde o anterior; sem `unsafe`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::manifest::{FileEntry, Manifest};
use crate::verify::sha256_hex;

/// Sufixo do backup do arquivo substituído durante o commit.
const SUFIXO_BACKUP: &str = ".wyd-bak";

/// De onde vêm os bytes do patch. O launcher real baixa por HTTPS; o teste lê de um
/// diretório. A porta existe para que a aplicação não dependa de rede.
pub trait Fonte {
    /// Lê os bytes do arquivo declarado, ou devolve o erro de I/O da fonte.
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>>;
}

/// Fonte que lê `raiz/<path>` de um diretório — pacote baixado ou fixture de teste.
#[derive(Debug, Clone)]
pub struct FonteDeDiretorio {
    raiz: PathBuf,
}

impl FonteDeDiretorio {
    /// Cria a fonte apontando para `raiz`.
    pub fn new(raiz: impl Into<PathBuf>) -> Self {
        Self { raiz: raiz.into() }
    }
}

impl Fonte for FonteDeDiretorio {
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>> {
        fs::read(self.raiz.join(&arquivo.path))
    }
}

/// Resultado de uma aplicação bem-sucedida.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Aplicado {
    /// Caminhos relativos escritos, na ordem do manifesto.
    pub caminhos: Vec<String>,
}

impl Aplicado {
    /// `true` quando o patch não tinha arquivo nenhum.
    pub fn is_empty(&self) -> bool {
        self.caminhos.is_empty()
    }
}

/// Falha de aplicação do patch.
#[derive(Debug, Error)]
pub enum PatchError {
    /// A fonte não entregou os bytes do arquivo.
    #[error("fonte do patch falhou em {path}: {fonte}")]
    Fonte {
        /// Caminho relativo declarado.
        path: String,
        /// Erro de I/O da fonte.
        #[source]
        fonte: io::Error,
    },
    /// O tamanho entregue difere do declarado — patch corrompido.
    #[error("patch corrompido em {path}: tamanho {actual} difere do declarado {expected}")]
    Size {
        /// Caminho relativo declarado.
        path: String,
        /// Tamanho declarado no manifesto.
        expected: u64,
        /// Tamanho medido na fonte.
        actual: u64,
    },
    /// O `sha256` entregue difere do declarado — patch corrompido.
    #[error("patch corrompido em {path}: sha256 difere do declarado {expected}")]
    Hash {
        /// Caminho relativo declarado.
        path: String,
        /// Hash declarado no manifesto.
        expected: String,
        /// Hash medido na fonte.
        actual: String,
    },
    /// O caminho declarado escaparia da raiz do cliente.
    #[error("caminho fora da raiz do cliente: {path}")]
    ForaDaRaiz {
        /// Caminho recusado.
        path: String,
    },
    /// Falha de I/O ao escrever na raiz do cliente; o que já foi aplicado voltou atrás.
    #[error("falha ao aplicar {path}: {fonte} (rollback executado)")]
    Destino {
        /// Caminho relativo em que a escrita falhou.
        path: String,
        /// Erro de I/O do destino.
        #[source]
        fonte: io::Error,
    },
}

/// Um arquivo já commitado, com o que é preciso para desfazer.
struct Feito {
    destino: PathBuf,
    backup: Option<PathBuf>,
    temporario: PathBuf,
}

/// Aplica o manifesto sob `raiz`, lendo os bytes de `fonte`.
///
/// A conferência de todos os arquivos acontece antes da primeira escrita. `Err` garante
/// que a raiz do cliente ficou no estado anterior.
pub fn aplicar(
    manifesto: &Manifest,
    fonte: &mut dyn Fonte,
    raiz: &Path,
) -> Result<Aplicado, PatchError> {
    let mut conferidos: Vec<(&str, Vec<u8>)> = Vec::with_capacity(manifesto.files.len());
    for arquivo in &manifesto.files {
        if !caminho_seguro(&arquivo.path) {
            return Err(PatchError::ForaDaRaiz {
                path: arquivo.path.clone(),
            });
        }
        let bytes = fonte.ler(arquivo).map_err(|fonte| PatchError::Fonte {
            path: arquivo.path.clone(),
            fonte,
        })?;
        if bytes.len() as u64 != arquivo.size {
            return Err(PatchError::Size {
                path: arquivo.path.clone(),
                expected: arquivo.size,
                actual: bytes.len() as u64,
            });
        }
        let hash = sha256_hex(&bytes);
        if hash != arquivo.sha256 {
            return Err(PatchError::Hash {
                path: arquivo.path.clone(),
                expected: arquivo.sha256.clone(),
                actual: hash,
            });
        }
        conferidos.push((arquivo.path.as_str(), bytes));
    }

    let mut feitos: Vec<Feito> = Vec::with_capacity(conferidos.len());
    for (indice, (relativo, bytes)) in conferidos.iter().enumerate() {
        if let Err((relativo, fonte)) = commitar(raiz, relativo, bytes, indice, &mut feitos) {
            desfazer(&feitos);
            return Err(PatchError::Destino {
                path: relativo,
                fonte,
            });
        }
    }

    for feito in &feitos {
        if let Some(backup) = &feito.backup {
            let _ = fs::remove_file(backup);
        }
    }
    Ok(Aplicado {
        caminhos: conferidos
            .iter()
            .map(|(relativo, _)| (*relativo).to_string())
            .collect(),
    })
}

/// Commita um arquivo; em falha devolve o caminho e o erro, sem desfazer sozinho.
fn commitar(
    raiz: &Path,
    relativo: &str,
    bytes: &[u8],
    indice: usize,
    feitos: &mut Vec<Feito>,
) -> Result<(), (String, io::Error)> {
    if !caminho_seguro(relativo) {
        return Err((
            relativo.to_string(),
            io::Error::new(io::ErrorKind::InvalidInput, "caminho fora da raiz"),
        ));
    }
    let destino = raiz.join(relativo);
    let destino = destino.as_path();
    let pai = destino.parent().ok_or_else(|| {
        (
            relativo.to_string(),
            io::Error::new(io::ErrorKind::InvalidInput, "destino sem diretório pai"),
        )
    })?;
    fs::create_dir_all(pai).map_err(|erro| (relativo.to_string(), erro))?;

    let nome = destino
        .file_name()
        .map(|nome| nome.to_string_lossy().into_owned())
        .unwrap_or_else(|| "arquivo".to_string());
    let temporario = pai.join(format!(".{nome}.{indice}.wyd-tmp"));
    let backup = pai.join(format!("{nome}{SUFIXO_BACKUP}"));

    fs::write(&temporario, bytes).map_err(|erro| (relativo.to_string(), erro))?;
    let tinha_anterior = destino.exists();
    if tinha_anterior {
        let _ = fs::remove_file(&backup);
        if let Err(erro) = fs::rename(destino, &backup) {
            let _ = fs::remove_file(&temporario);
            return Err((relativo.to_string(), erro));
        }
    }
    if let Err(erro) = fs::rename(&temporario, destino) {
        if tinha_anterior {
            let _ = fs::rename(&backup, destino);
        }
        let _ = fs::remove_file(&temporario);
        return Err((relativo.to_string(), erro));
    }
    feitos.push(Feito {
        destino: destino.to_path_buf(),
        backup: tinha_anterior.then_some(backup),
        temporario,
    });
    Ok(())
}

/// Recusa caminho que sairia da raiz: só componente `Normal` e `.` são aceitos.
fn caminho_seguro(relativo: &str) -> bool {
    use std::path::Component;

    !relativo.is_empty()
        && Path::new(relativo)
            .components()
            .all(|componente| matches!(componente, Component::Normal(_) | Component::CurDir))
}

/// Desfaz, na ordem inversa, tudo que foi commitado.
fn desfazer(feitos: &[Feito]) {
    for feito in feitos.iter().rev() {
        let _ = fs::remove_file(&feito.destino);
        if let Some(backup) = &feito.backup {
            let _ = fs::rename(backup, &feito.destino);
        }
        let _ = fs::remove_file(&feito.temporario);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aplicado_vazio_e_vazio() {
        assert!(Aplicado::default().is_empty());
    }
}
