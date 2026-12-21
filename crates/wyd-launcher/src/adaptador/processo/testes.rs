//! Testes unitários do adaptador de processo local.

use std::fs::{self, TryLockError};
use std::io;
use std::process::{Child, Command, Stdio};

use super::apoio::{
    abrir_lock, caminhos_de_apoio, garantir_backup, gravar_atomico, travar_restauracao, WYD_BACKUP,
    WYD_EXE, WYD_LOCK_EXECUCAO, WYD_LOCK_GUARDA,
};
use super::{ler_pid_do_auxiliar, restaurar_ajuste_pendente};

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

fn comando_auxiliar(stdout: Stdio) -> Child {
    #[cfg(unix)]
    let mut comando = Command::new("/bin/true");
    #[cfg(windows)]
    let mut comando = {
        let mut comando = Command::new("cmd.exe");
        comando.args(["/C", "exit", "0"]);
        comando
    };
    #[cfg(not(any(unix, windows)))]
    let mut comando = Command::new("true");
    // O processo de teste encerra sem escrever no stdout.
    comando
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(Stdio::null());
    comando.spawn().expect("iniciar auxiliar de teste")
}

#[test]
fn auxiliar_sem_stdout_falha() {
    let erro = ler_pid_do_auxiliar(comando_auxiliar(Stdio::null()))
        .expect_err("auxiliar sem stdout deve falhar");
    assert_eq!(erro.kind(), io::ErrorKind::Other);
    assert_eq!(erro.to_string(), "auxiliar do launcher sem stdout");
}

#[test]
fn auxiliar_encerrado_antes_de_iniciar_cliente_falha() {
    let erro = ler_pid_do_auxiliar(comando_auxiliar(Stdio::piped()))
        .expect_err("auxiliar sem PID deve falhar");
    assert_eq!(erro.kind(), io::ErrorKind::Other);
    assert_eq!(
        erro.to_string(),
        "auxiliar do launcher encerrou antes de iniciar o cliente"
    );
}
