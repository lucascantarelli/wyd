#![cfg(target_os = "linux")]
//! Supervisão do processo do cliente no adaptador local (`ProcessoLocal`).
//!
//! Os testes usam `/proc` para observar o que o sistema operacional faz com o filho do launcher:
//! ele precisa ser recolhido quando termina (sem ficar zumbi) e não pode herdar os descritores de
//! entrada/saída do launcher, sob pena de manter aberto um pipe cuja escrita deveria terminar junto
//! com o launcher.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use wyd_launcher::adaptador::processo::ProcessoLocal;
use wyd_launcher::porta::processo::Processo;

fn processo_vivo(pid: u32) -> Option<String> {
    fs::read_to_string(PathBuf::from(format!("/proc/{pid}/stat"))).ok()
}

fn aguardar_recolhimento(pid: u32) {
    let limite = Instant::now() + Duration::from_secs(2);
    while Instant::now() < limite {
        if processo_vivo(pid).is_none() {
            return;
        }
        std::thread::yield_now();
    }
    let estado = processo_vivo(pid).unwrap_or_else(|| "desapareceu".to_string());
    panic!("processo {pid} não foi recolhido após 2 s: {estado}");
}

fn aguardar_arquivo(caminho: &Path) -> String {
    let limite = Instant::now() + Duration::from_secs(2);
    while Instant::now() < limite {
        if let Ok(texto) = fs::read_to_string(caminho) {
            if texto.lines().count() >= 3 {
                return texto;
            }
        }
        std::thread::yield_now();
    }
    panic!("o filho não gravou os descritores em {}", caminho.display());
}

#[test]
fn processo_filho_encerrado_e_recolhido_sem_zumbi() {
    let dir = tempfile::tempdir().expect("temporário");
    let pid = ProcessoLocal::default()
        .iniciar(
            Path::new("/bin/sh"),
            &["-c".to_string(), "exit 0".to_string()],
            dir.path(),
        )
        .expect("spawn");

    aguardar_recolhimento(pid);
}

#[test]
fn processo_filho_nao_herda_entrada_saida_do_launcher() {
    let dir = tempfile::tempdir().expect("temporário");
    let marcador = dir.path().join("fds.txt");
    let script = "p=$$\nreadlink /proc/$p/fd/0 > \"$1\"\nreadlink /proc/$p/fd/1 >> \"$1\"\nreadlink /proc/$p/fd/2 >> \"$1\"";
    let _pid = ProcessoLocal::default()
        .iniciar(
            Path::new("/bin/sh"),
            &[
                "-c".to_string(),
                script.to_string(),
                "sh".to_string(),
                marcador.display().to_string(),
            ],
            dir.path(),
        )
        .expect("spawn");

    let texto = aguardar_arquivo(&marcador);
    let linhas: Vec<&str> = texto.lines().collect();
    assert_eq!(linhas.len(), 3, "saída inesperada do filho: {texto:?}");
    for (fd, alvo) in linhas.iter().enumerate() {
        assert_eq!(
            *alvo, "/dev/null",
            "fd {fd} do filho herdou o descritor do launcher: {alvo}"
        );
    }
}
