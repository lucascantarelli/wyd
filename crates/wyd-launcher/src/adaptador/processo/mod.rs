//! Adaptador de processo local para a porta [`crate::porta::processo::Processo`].
//!
//! Usa `std::process::Command` sem shell; os argumentos entram um a um e o diretório de trabalho
//! é a pasta do jogo, que é o contrato observado pelo cliente.
//!
//! O cliente 7662 pede as seis texturas de render target com `D3DPOOL_MANAGED` (`1`), combinação
//! recusada pelo Direct3D 9 moderno com `D3DERR_INVALIDCALL`; o `WYD.log` registra
//! `Error in Init Render Target Texture` e o cliente não desenha. O ajuste troca apenas esse
//! imediato para `D3DPOOL_DEFAULT` (`0`) no arquivo **enquanto o cliente roda**, por um processo
//! auxiliar do próprio launcher; ao fim da execução o arquivo original é restaurado, para manter
//! a identidade de build 7662 (`SHA-256` original) exigida pela captura.
//!
//! A troca em disco é protegida por três peças na pasta do jogo:
//!
//! - [`WYD_BACKUP`]: cópia de recuperação do `WYD.exe` original (`SHA-256` conferido contra a
//!   build 7662), gravada antes do ajuste e mantida enquanto o arquivo estiver ajustado; se o
//!   launcher/auxiliar morrer, a próxima abertura do launcher restaura o original (ou mantém o
//!   backup se um cliente antigo ainda estiver em uso) e a próxima execução também restaura ao
//!   fechar o cliente;
//! - `WYDLauncher.guarda.lock`: trava exclusiva curta que serializa escrever o backup, aplicar o
//!   ajuste e restaurar o original entre auxiliares;
//! - `WYDLauncher.execucao.lock`: trava compartilhada presa por cada auxiliar enquanto o cliente
//!   dele roda; só quem consegue a trava exclusiva depois de soltar a sua — ou seja, o último
//!   cliente a sair — restaura o original. Vários clientes simultâneos compartilham o mesmo
//!   arquivo ajustado sem um restaurar por cima do outro.
//!
//! A escrita do `WYD.exe`, do backup e da restauração usa arquivo temporário + troca atômica, para
//! que uma queda no meio da gravação não deixe o executável truncado.
//!
//! O cliente não herda `stdin`/`stdout`/`stderr` do launcher (`Stdio::null`): um launcher cuja saída
//! é capturada em pipe não pode ficar preso aberto pelo cliente, que continua rodando depois que a
//! janela fecha. Um thread de fundo espera o filho e o recolhe, evitando zumbi no Unix; o `Child`
//! fica em um `Arc<Mutex<Option<Child>>>` para que uma falha ao criar o thread encerre e recolha o
//! filho antes de devolver o erro.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::dominio::integridade::sha256_hex;
use crate::porta::processo::Processo;

/// Nome do executável do cliente na pasta do jogo.
const WYD_EXE: &str = "WYD.exe";
/// Tamanho exato da build 7662 usada nas capturas.
const WYD_TAMANHO: usize = 2_347_008;
/// `SHA-256` da build 7662 original (`registro-do-cliente.md` §4).
const WYD_SHA256_ORIGINAL: &str =
    "04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8";
/// `SHA-256` depois do ajuste dos seis imediatos de pool.
const WYD_SHA256_AJUSTADO: &str =
    "85d792dd550bc12f5432bffbf04c5969eceaad91b9708cea2ca9cfbbca483f3c";
/// Offsets no arquivo das seis chamadas `D3DXCreateTexture` de render target.
const WYD_OFFSETS_RENDER_TARGET: [usize; 6] =
    [0xc103c, 0xc1120, 0xc119f, 0xc122c, 0xc12d9, 0xc1350];
/// Cópia de recuperação do `WYD.exe` original, ao lado do executável.
const WYD_BACKUP: &str = "WYD.exe.original-wydlauncher";
/// Trava curta que serializa backup, ajuste e restauração entre auxiliares.
const WYD_LOCK_GUARDA: &str = "WYDLauncher.guarda.lock";
/// Trava compartilhada pelos auxiliares com cliente rodando; exclusiva para restaurar.
const WYD_LOCK_EXECUCAO: &str = "WYDLauncher.execucao.lock";
/// Tentativas de restauração enquanto o `WYD.exe` ainda está em uso.
const TENTATIVAS_RESTAURAR: u32 = 20;
/// Intervalo entre tentativas de restauração.
const INTERVALO_RESTAURAR: Duration = Duration::from_millis(250);

/// Inicia um processo local com diretório de trabalho próprio.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessoLocal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VarianteWyd {
    Original,
    Ajustado,
}

struct CaminhosApoio {
    backup: PathBuf,
    guarda: PathBuf,
    execucao: PathBuf,
}

fn retirar_filho(filho: &Mutex<Option<Child>>) -> Option<Child> {
    match filho.lock() {
        Ok(mut guarda) => guarda.take(),
        Err(envenenado) => envenenado.into_inner().take(),
    }
}

fn eh_wyd(programa: &Path) -> bool {
    programa
        .file_name()
        .and_then(|nome| nome.to_str())
        .is_some_and(|nome| nome.eq_ignore_ascii_case(WYD_EXE))
}

fn variante_wyd(bytes: &[u8]) -> Option<VarianteWyd> {
    if bytes.len() != WYD_TAMANHO {
        return None;
    }
    match sha256_hex(bytes).as_str() {
        WYD_SHA256_ORIGINAL => Some(VarianteWyd::Original),
        WYD_SHA256_AJUSTADO => Some(VarianteWyd::Ajustado),
        _ => None,
    }
}

fn precisa_ajuste_render_target(programa: &Path) -> bool {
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

fn caminhos_de_apoio(programa: &Path) -> CaminhosApoio {
    let pasta = pasta_de_apoio(programa);
    CaminhosApoio {
        backup: pasta.join(WYD_BACKUP),
        guarda: pasta.join(WYD_LOCK_GUARDA),
        execucao: pasta.join(WYD_LOCK_EXECUCAO),
    }
}

fn abrir_lock(caminho: &Path) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(caminho)
}

fn gravar_atomico(destino: &Path, bytes: &[u8]) -> io::Result<()> {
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

fn bytes_originais(bytes: &[u8], variante: VarianteWyd) -> io::Result<Vec<u8>> {
    match variante {
        VarianteWyd::Original => Ok(bytes.to_vec()),
        VarianteWyd::Ajustado => {
            let mut original = bytes.to_vec();
            for offset in WYD_OFFSETS_RENDER_TARGET {
                original[offset + 1] = 0x01;
            }
            if variante_wyd(&original) != Some(VarianteWyd::Original) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "não foi possível reconstruir o WYD.exe original",
                ));
            }
            Ok(original)
        }
    }
}

fn bytes_ajustados(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut ajustado = bytes.to_vec();
    for offset in WYD_OFFSETS_RENDER_TARGET {
        ajustado[offset + 1] = 0x00;
    }
    if variante_wyd(&ajustado) != Some(VarianteWyd::Ajustado) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "não foi possível montar o WYD.exe com o ajuste de render target",
        ));
    }
    Ok(ajustado)
}

fn garantir_backup(backup: &Path, original: &[u8]) -> io::Result<()> {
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
fn travar_restauracao(apoio: &CaminhosApoio) -> io::Result<Option<(File, File)>> {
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
fn finalizar_e_restaurar(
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

/// Restaura, na abertura do launcher, um `WYD.exe` deixado ajustado por queda do auxiliar.
///
/// Não altera arquivo fora da build 7662 nem espera auxiliar ativo: se a trava compartilhada de
/// execução estiver ocupada, devolve `Ok(())` sem tocar no executável nem no backup. Se o arquivo
/// estiver ajustado e a troca atômica falhar (por exemplo, cliente antigo ainda segurando o
/// executável no Windows), devolve o erro e preserva o backup para a próxima abertura ou para a
/// restauração normal ao sair do cliente.
pub fn restaurar_ajuste_pendente(programa: &Path) -> io::Result<()> {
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

/// Executa o cliente 7662 no modo auxiliar do launcher, com o ajuste de render target ativo
/// só durante a execução e o `WYD.exe` original restaurado quando o último cliente termina.
///
/// `ao_iniciar` recebe o PID do cliente assim que ele é criado, antes de o auxiliar aguardar o
/// término; o modo headless do launcher usa esse retorno para devolver o PID ao botão Jogar.
/// Arquivo fora da build 7662 conhecida é recusado sem alteração. Antes de ajustar, grava o
/// backup de recuperação; dois clientes simultâneos compartilham o ajuste e só o último a sair
/// restaura o original.
pub fn executar_cliente_ajustado<F>(
    programa: &Path,
    argumentos: &[String],
    diretorio: &Path,
    ao_iniciar: F,
) -> io::Result<()>
where
    F: FnOnce(u32),
{
    let apoio = caminhos_de_apoio(programa);
    let arquivo_execucao = abrir_lock(&apoio.execucao)?;
    arquivo_execucao.lock_shared()?;

    let original = {
        let arquivo_guarda = abrir_lock(&apoio.guarda)?;
        arquivo_guarda.lock()?;
        let bytes = fs::read(programa)?;
        let variante = variante_wyd(&bytes).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "WYD.exe fora da build 7662 esperada; o ajuste de render target não foi aplicado",
            )
        })?;
        let original = bytes_originais(&bytes, variante)?;
        garantir_backup(&apoio.backup, &original)?;
        if variante == VarianteWyd::Original {
            let ajustado = bytes_ajustados(&bytes)?;
            if let Err(erro) = gravar_atomico(programa, &ajustado) {
                let _ = fs::remove_file(&apoio.backup);
                return Err(erro);
            }
        }
        original
    };

    let mut filho = match Command::new(programa)
        .args(argumentos)
        .current_dir(diretorio)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(filho) => filho,
        Err(erro) => {
            let _ = finalizar_e_restaurar(programa, &apoio, &original, arquivo_execucao);
            return Err(erro);
        }
    };
    ao_iniciar(filho.id());
    let _ = filho.wait();
    finalizar_e_restaurar(programa, &apoio, &original, arquivo_execucao)?;
    Ok(())
}

fn iniciar_pelo_auxiliar(
    programa: &Path,
    argumentos: &[String],
    diretorio: &Path,
) -> io::Result<u32> {
    let executavel = std::env::current_exe()?;
    let mut comando = Command::new(executavel);
    comando
        .arg("--executar-cliente-ajustado")
        .arg(programa)
        .arg(diretorio)
        .arg(argumentos.len().to_string());
    for argumento in argumentos {
        comando.arg(argumento);
    }
    comando
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut auxiliar = comando.spawn()?;
    let Some(stdout) = auxiliar.stdout.take() else {
        let _ = auxiliar.kill();
        return Err(io::Error::other("auxiliar do launcher sem stdout"));
    };
    let mut leitor = BufReader::new(stdout);
    let mut linha = String::new();
    let lidos = leitor.read_line(&mut linha)?;
    if lidos == 0 {
        let _ = auxiliar.wait();
        return Err(io::Error::other(
            "auxiliar do launcher encerrou antes de iniciar o cliente",
        ));
    }
    linha.trim().parse::<u32>().map_err(|erro| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("PID inválido devolvido pelo auxiliar do launcher: {erro}"),
        )
    })
}

impl Processo for ProcessoLocal {
    fn iniciar(&self, programa: &Path, argumentos: &[String], diretorio: &Path) -> io::Result<u32> {
        if precisa_ajuste_render_target(programa) {
            return iniciar_pelo_auxiliar(programa, argumentos, diretorio);
        }
        let filho = Command::new(programa)
            .args(argumentos)
            .current_dir(diretorio)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let pid = filho.id();
        let filho = Arc::new(Mutex::new(Some(filho)));
        let para_recolher = Arc::clone(&filho);
        match thread::Builder::new()
            .name(format!("wyd-cliente-{pid}"))
            .spawn(move || {
                if let Some(mut crianca) = retirar_filho(&para_recolher) {
                    let _ = crianca.wait();
                }
            }) {
            Ok(_) => Ok(pid),
            Err(erro) => {
                if let Some(mut crianca) = retirar_filho(&filho) {
                    let _ = crianca.kill();
                    let _ = crianca.wait();
                }
                Err(erro)
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_exclusiva_serializa_duas_operacoes() {
        let dir = tempfile::tempdir().expect("temporário");
        let caminho = dir.path().join(WYD_LOCK_GUARDA);
        let primeira = abrir_lock(&caminho).expect("abrir");
        primeira.lock().expect("travar");
        let segunda = abrir_lock(&caminho).expect("abrir");
        let erro = segunda
            .try_lock()
            .expect_err("deve recusar enquanto ocupada");
        assert!(
            matches!(erro, TryLockError::WouldBlock),
            "esperava WouldBlock, veio {erro:?}"
        );
        drop(primeira);
        segunda.lock().expect("travar depois de soltar");
    }

    #[test]
    fn execucao_compartilhada_so_libera_quando_o_ultimo_sai() {
        let dir = tempfile::tempdir().expect("temporário");
        let caminho = dir.path().join(WYD_LOCK_EXECUCAO);
        let primeiro = abrir_lock(&caminho).expect("abrir");
        primeiro.lock_shared().expect("compartilhada 1");
        let segundo = abrir_lock(&caminho).expect("abrir");
        segundo.lock_shared().expect("compartilhada 2");
        let terceiro = abrir_lock(&caminho).expect("abrir");
        assert!(
            terceiro.try_lock().is_err(),
            "exclusiva não pode entrar com dois clientes"
        );
        drop(primeiro);
        assert!(
            terceiro.try_lock().is_err(),
            "exclusiva não pode entrar com um cliente"
        );
        drop(segundo);
        terceiro
            .try_lock()
            .expect("exclusiva depois do último cliente");
    }

    #[test]
    fn gravar_atomico_troca_o_conteudo_sem_deixar_temporario() {
        let dir = tempfile::tempdir().expect("temporário");
        let caminho = dir.path().join(WYD_EXE);
        fs::write(&caminho, b"antigo").expect("inicial");
        gravar_atomico(&caminho, b"novo").expect("gravar");
        assert_eq!(fs::read(&caminho).expect("ler"), b"novo");
        let sobras: Vec<_> = fs::read_dir(dir.path())
            .expect("dir")
            .filter_map(Result::ok)
            .filter(|entrada| entrada.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(sobras.is_empty(), "temporário sobrou: {sobras:?}");
    }

    #[test]
    fn backup_invalido_e_reescrito_com_o_original() {
        let dir = tempfile::tempdir().expect("temporário");
        let backup = dir.path().join(WYD_BACKUP);
        fs::write(&backup, b"corrompido").expect("corromper");
        garantir_backup(&backup, b"original").expect("garantir");
        assert_eq!(fs::read(&backup).expect("ler"), b"original");
        garantir_backup(&backup, b"original").expect("idempotente");
    }

    #[test]
    fn recuperacao_na_abertura_ignora_arquivo_fora_da_build() {
        let dir = tempfile::tempdir().expect("temporário");
        let programa = dir.path().join(WYD_EXE);
        let backup = dir.path().join(WYD_BACKUP);
        fs::write(&programa, b"fora da build").expect("programa");
        fs::write(&backup, b"backup").expect("backup");
        restaurar_ajuste_pendente(&programa).expect("ignorar arquivo fora da build");
        assert_eq!(fs::read(&programa).expect("ler"), b"fora da build");
        assert_eq!(fs::read(&backup).expect("ler"), b"backup");
    }

    #[test]
    fn recuperacao_na_abertura_preserva_backup_com_arquivo_ausente() {
        let dir = tempfile::tempdir().expect("temporário");
        let programa = dir.path().join(WYD_EXE);
        let backup = dir.path().join(WYD_BACKUP);
        fs::write(&backup, b"backup").expect("backup");
        restaurar_ajuste_pendente(&programa).expect("ausente não falha");
        assert!(!programa.exists(), "não deve criar o executável");
        assert_eq!(fs::read(&backup).expect("ler"), b"backup");
    }

    #[test]
    fn recuperacao_na_abertura_respeita_auxiliar_ativo() {
        let dir = tempfile::tempdir().expect("temporário");
        let programa = dir.path().join(WYD_EXE);
        let backup = dir.path().join(WYD_BACKUP);
        fs::write(&programa, b"ajustado").expect("programa");
        fs::write(&backup, b"backup").expect("backup");
        let apoio = caminhos_de_apoio(&programa);
        let execucao = abrir_lock(&apoio.execucao).expect("abrir trava");
        execucao.lock_shared().expect("auxiliar ativo");
        assert!(
            travar_restauracao(&apoio)
                .expect("consultar trava")
                .is_none(),
            "exclusiva não pode entrar com auxiliar ativo"
        );
        restaurar_ajuste_pendente(&programa).expect("abertura não pode falhar nem bloquear");
        assert_eq!(fs::read(&programa).expect("ler"), b"ajustado");
        assert_eq!(fs::read(&backup).expect("ler"), b"backup");
        drop(execucao);
        let travas = travar_restauracao(&apoio)
            .expect("travar")
            .expect("sem auxiliar, exclusiva entra");
        let guarda = abrir_lock(&apoio.guarda).expect("abrir guarda");
        assert!(
            guarda.try_lock().is_err(),
            "a guarda deve ficar presa junto com a execução"
        );
        drop(travas);
        guarda.try_lock().expect("guarda liberada com as travas");
    }

    #[test]
    fn recuperacao_na_abertura_preserva_backup_quando_leitura_falha() {
        let dir = tempfile::tempdir().expect("temporário");
        let programa = dir.path().join(WYD_EXE);
        let backup = dir.path().join(WYD_BACKUP);
        fs::create_dir(&programa).expect("diretório no lugar do executável");
        fs::write(&backup, b"backup").expect("backup");
        assert!(restaurar_ajuste_pendente(&programa).is_err());
        assert!(programa.is_dir());
        assert_eq!(fs::read(&backup).expect("ler"), b"backup");
    }
}
