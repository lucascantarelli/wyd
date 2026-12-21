//! Arquivos de apoio do ajuste de render target: variante, backup, travas e restauração.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::dominio::build_wyd;
pub(super) use crate::dominio::build_wyd::VarianteWyd;

/// Nome do executável do cliente na pasta do jogo.
pub(super) const WYD_EXE: &str = "WYD.exe";
/// Cópia de recuperação do `WYD.exe` original, ao lado do executável.
pub(super) const WYD_BACKUP: &str = "WYD.exe.original-wydlauncher";
/// Trava curta que serializa backup, ajuste e restauração entre auxiliares.
pub(super) const WYD_LOCK_GUARDA: &str = "WYDLauncher.guarda.lock";
/// Trava compartilhada pelos auxiliares com cliente rodando; exclusiva para restaurar.
pub(super) const WYD_LOCK_EXECUCAO: &str = "WYDLauncher.execucao.lock";
/// Tentativas de restauração enquanto o `WYD.exe` ainda está em uso.
const TENTATIVAS_RESTAURAR: u32 = 20;
/// Intervalo entre tentativas de restauração.
const INTERVALO_RESTAURAR: Duration = Duration::from_millis(250);

pub(super) struct CaminhosApoio {
    pub(super) backup: PathBuf,
    pub(super) guarda: PathBuf,
    pub(super) execucao: PathBuf,
}

fn eh_wyd(programa: &Path) -> bool {
    programa
        .file_name()
        .and_then(|nome| nome.to_str())
        .is_some_and(|nome| nome.eq_ignore_ascii_case(WYD_EXE))
}

pub(super) fn variante_wyd(bytes: &[u8]) -> Option<VarianteWyd> {
    build_wyd::variante_wyd(bytes)
}

pub(super) fn precisa_ajuste_render_target(programa: &Path) -> bool {
    eh_wyd(programa)
        && fs::read(programa)
            .ok()
            .and_then(|bytes| variante_wyd(&bytes))
            .is_some()
}

fn pasta_de_apoio(programa: &Path) -> PathBuf {
    match programa.parent() {
        Some(pai) if !pai.as_os_str().is_empty() => pai.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

pub(super) fn caminhos_de_apoio(programa: &Path) -> CaminhosApoio {
    let pasta = pasta_de_apoio(programa);
    CaminhosApoio {
        backup: pasta.join(WYD_BACKUP),
        guarda: pasta.join(WYD_LOCK_GUARDA),
        execucao: pasta.join(WYD_LOCK_EXECUCAO),
    }
}

pub(super) fn abrir_lock(caminho: &Path) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(caminho)
}

pub(super) fn gravar_atomico(destino: &Path, bytes: &[u8]) -> io::Result<()> {
    let nome = destino
        .file_name()
        .and_then(|nome| nome.to_str())
        .unwrap_or("arquivo");
    let temporario =
        destino.with_file_name(format!(".{nome}.wydlauncher-{}.tmp", std::process::id()));
    if let Err(erro) = fs::write(&temporario, bytes) {
        let _ = fs::remove_file(&temporario);
        return Err(erro);
    }
    if let Err(erro) = fs::rename(&temporario, destino) {
        let _ = fs::remove_file(&temporario);
        return Err(erro);
    }
    Ok(())
}

pub(super) fn bytes_originais(bytes: &[u8], variante: VarianteWyd) -> io::Result<Vec<u8>> {
    build_wyd::bytes_originais(bytes, variante).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "não foi possível reconstruir o WYD.exe original",
        )
    })
}

pub(super) fn bytes_ajustados(bytes: &[u8]) -> io::Result<Vec<u8>> {
    build_wyd::bytes_ajustados(bytes).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "não foi possível montar o WYD.exe com o ajuste de render target",
        )
    })
}

pub(super) fn garantir_backup(backup: &Path, original: &[u8]) -> io::Result<()> {
    if let Ok(existente) = fs::read(backup) {
        if existente == original {
            return Ok(());
        }
    }
    gravar_atomico(backup, original)
}

fn tentar_restaurar_wyd(programa: &Path, original: &[u8]) -> io::Result<()> {
    gravar_atomico(programa, original)?;
    let lido = fs::read(programa)?;
    if variante_wyd(&lido) == Some(VarianteWyd::Original) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "WYD.exe restaurado não confere com a build 7662 original",
        ))
    }
}

fn restaurar_wyd(programa: &Path, original: &[u8]) -> io::Result<()> {
    let mut ultimo = io::Error::other("falha ao restaurar o WYD.exe original");
    for tentativa in 0..TENTATIVAS_RESTAURAR {
        match tentar_restaurar_wyd(programa, original) {
            Ok(()) => return Ok(()),
            Err(erro) => {
                ultimo = erro;
                if tentativa + 1 < TENTATIVAS_RESTAURAR {
                    thread::sleep(INTERVALO_RESTAURAR);
                }
            }
        }
    }
    Err(ultimo)
}

/// Pega as travas exclusivas de execução e guarda, ou devolve `None` se houver auxiliar ativo.
/// O par devolvido mantém as duas travas presas até ser descartado.
pub(super) fn travar_restauracao(apoio: &CaminhosApoio) -> io::Result<Option<(File, File)>> {
    let execucao = abrir_lock(&apoio.execucao)?;
    match execucao.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(erro)) => return Err(erro),
    }
    let guarda = abrir_lock(&apoio.guarda)?;
    guarda.lock()?;
    Ok(Some((execucao, guarda)))
}

/// Fecha a execução deste auxiliar e restaura o original só se nenhum outro cliente estiver
/// ativo. A trava compartilhada é solta antes da tentativa exclusiva; quem perder a disputa
/// para outro cliente deixa a restauração para o último que sair.
pub(super) fn finalizar_e_restaurar(
    programa: &Path,
    apoio: &CaminhosApoio,
    original: &[u8],
    arquivo_execucao: File,
) -> io::Result<()> {
    drop(arquivo_execucao);
    let Some(_travas) = travar_restauracao(apoio)? else {
        return Ok(());
    };
    let atual = fs::read(programa)?;
    match variante_wyd(&atual) {
        Some(VarianteWyd::Original) => {
            let _ = fs::remove_file(&apoio.backup);
            Ok(())
        }
        Some(VarianteWyd::Ajustado) => {
            restaurar_wyd(programa, original)?;
            let _ = fs::remove_file(&apoio.backup);
            Ok(())
        }
        None => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "WYD.exe fora da build 7662 esperada ao restaurar; backup preservado",
        )),
    }
}

pub(super) fn restaurar_ajuste_pendente(programa: &Path) -> io::Result<()> {
    if !eh_wyd(programa) {
        return Ok(());
    }
    let apoio = caminhos_de_apoio(programa);
    let Some(_travas) = travar_restauracao(&apoio)? else {
        return Ok(());
    };
    let bytes = match fs::read(programa) {
        Ok(bytes) => bytes,
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(erro) => return Err(erro),
    };
    match variante_wyd(&bytes) {
        Some(VarianteWyd::Original) => {
            let _ = fs::remove_file(&apoio.backup);
            Ok(())
        }
        Some(VarianteWyd::Ajustado) => {
            let original = bytes_originais(&bytes, VarianteWyd::Ajustado)?;
            garantir_backup(&apoio.backup, &original)?;
            tentar_restaurar_wyd(programa, &original)?;
            let _ = fs::remove_file(&apoio.backup);
            Ok(())
        }
        None => Ok(()),
    }
}
