//! Caso de uso de aplicação do patch (`WYDLCH-F1`, `RF-LCH-003` e `RF-LCH-004`).
//!
//! A aplicação tem duas fases e nenhuma delas escreve antes de o patch inteiro estar conferido:
//!
//! 1. **conferência** — cada arquivo é lido da fonte ([`Fonte`]) e comparado com `size` e `sha256`
//!    pelo domínio. Divergência recusa o patch inteiro sem tocar na raiz;
//! 2. **commit** — cada arquivo é escrito num temporário ao lado do destino, o destino anterior
//!    (quando existe) é renomeado para `.wyd-bak` e o temporário toma o lugar. Qualquer falha de
//!    I/O desfaz o que já foi aplicado, na ordem inversa, e restaura o backup.
//!
//! Este módulo não conhece filesystem nem HTTP: recebe [`Fonte`] e [`Arquivo`] por injeção.

use std::io;
use std::path::Path;

use thiserror::Error;

use crate::dominio::integridade::{self, conferir, IntegridadeError};
use crate::modelo::manifesto::Manifest;
use crate::modelo::patch::Aplicado;
use crate::porta::arquivo::Arquivo;
use crate::porta::fonte_http::Fonte;

/// Sufixo do backup do arquivo substituído durante o commit.
const SUFIXO_BACKUP: &str = ".wyd-bak";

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
    destino: std::path::PathBuf,
    backup: Option<std::path::PathBuf>,
    temporario: std::path::PathBuf,
}

/// Aplica o manifesto sob `raiz`, lendo os bytes de `fonte` e usando `arquivo` como filesystem.
///
/// A conferência de todos os arquivos acontece antes da primeira escrita. `Err` garante
/// que a raiz do cliente ficou no estado anterior.
pub fn aplicar(
    manifesto: &Manifest,
    fonte: &mut dyn Fonte,
    arquivo: &dyn Arquivo,
    raiz: &Path,
) -> Result<Aplicado, PatchError> {
    let mut conferidos: Vec<(&str, Vec<u8>)> = Vec::with_capacity(manifesto.files.len());
    for item in &manifesto.files {
        if !integridade::caminho_dentro_da_raiz(&item.path) {
            return Err(PatchError::ForaDaRaiz {
                path: item.path.clone(),
            });
        }
        let bytes = fonte.ler(item).map_err(|fonte| PatchError::Fonte {
            path: item.path.clone(),
            fonte,
        })?;
        if let Some(erro) = conferir(item, &bytes) {
            return Err(match erro {
                IntegridadeError::Size { esperado, obtido } => PatchError::Size {
                    path: item.path.clone(),
                    expected: esperado,
                    actual: obtido,
                },
                IntegridadeError::Hash { esperado, obtido } => PatchError::Hash {
                    path: item.path.clone(),
                    expected: esperado,
                    actual: obtido,
                },
            });
        }
        conferidos.push((item.path.as_str(), bytes));
    }

    let mut feitos: Vec<Feito> = Vec::with_capacity(conferidos.len());
    for (indice, (relativo, bytes)) in conferidos.iter().enumerate() {
        if let Err((relativo, fonte)) =
            commitar(arquivo, raiz, relativo, bytes, indice, &mut feitos)
        {
            desfazer(arquivo, &feitos);
            return Err(PatchError::Destino {
                path: relativo,
                fonte,
            });
        }
    }

    for feito in &feitos {
        if let Some(backup) = &feito.backup {
            let _ = arquivo.remover(backup);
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
    arquivo: &dyn Arquivo,
    raiz: &Path,
    relativo: &str,
    bytes: &[u8],
    indice: usize,
    feitos: &mut Vec<Feito>,
) -> Result<(), (String, io::Error)> {
    if !integridade::caminho_dentro_da_raiz(relativo) {
        return Err((
            relativo.to_string(),
            io::Error::new(io::ErrorKind::InvalidInput, "caminho fora da raiz"),
        ));
    }
    let destino = raiz.join(relativo);
    let pai = destino.parent().ok_or_else(|| {
        (
            relativo.to_string(),
            io::Error::new(io::ErrorKind::InvalidInput, "destino sem diretório pai"),
        )
    })?;
    arquivo
        .criar_diretorios(pai)
        .map_err(|erro| (relativo.to_string(), erro))?;

    let nome = destino
        .file_name()
        .map(|nome| nome.to_string_lossy().into_owned())
        .unwrap_or_else(|| "arquivo".to_string());
    let temporario = pai.join(format!(".{nome}.{indice}.wyd-tmp"));
    let backup = pai.join(format!("{nome}{SUFIXO_BACKUP}"));

    arquivo
        .escrever(&temporario, bytes)
        .map_err(|erro| (relativo.to_string(), erro))?;
    let tinha_anterior = arquivo.existe(&destino);
    if tinha_anterior {
        let _ = arquivo.remover(&backup);
        if let Err(erro) = arquivo.renomear(&destino, &backup) {
            let _ = arquivo.remover(&temporario);
            return Err((relativo.to_string(), erro));
        }
    }
    if let Err(erro) = arquivo.renomear(&temporario, &destino) {
        if tinha_anterior {
            let _ = arquivo.renomear(&backup, &destino);
        }
        let _ = arquivo.remover(&temporario);
        return Err((relativo.to_string(), erro));
    }
    feitos.push(Feito {
        destino,
        backup: tinha_anterior.then_some(backup),
        temporario,
    });
    Ok(())
}

/// Desfaz, na ordem inversa, tudo que foi commitado.
fn desfazer(arquivo: &dyn Arquivo, feitos: &[Feito]) {
    for feito in feitos.iter().rev() {
        let _ = arquivo.remover(&feito.destino);
        if let Some(backup) = &feito.backup {
            let _ = arquivo.renomear(backup, &feito.destino);
        }
        let _ = arquivo.remover(&feito.temporario);
    }
}
