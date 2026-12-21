//! Abertura do cliente (`WYD.exe`) — fachada do caso de uso com adaptadores locais.
//!
//! O caso de uso mora em [`crate::aplicacao::abrir_jogo`] e recebe as portas
//! [`crate::porta::arquivo::Arquivo`] e [`crate::porta::processo::Processo`]. Esta fachada
//! mantém as assinaturas históricas [`planejar`], [`abrir`] e [`iniciar`] com o adaptador de
//! arquivo local e o processo do sistema.

use std::path::Path;

use crate::adaptador::arquivo::ArquivoLocal;
use crate::adaptador::processo::ProcessoLocal;
use crate::aplicacao::abrir_jogo as caso;

pub use crate::aplicacao::abrir_jogo::{Aberto, JogoError, Plano, EXE_PADRAO};

/// Confere o executável e monta o plano, sem iniciar nada.
pub fn planejar(dir: &Path, exe: &str, extras: &[String]) -> Result<Plano, JogoError> {
    caso::planejar(&ArquivoLocal, dir, exe, extras)
}

fn processo_local() -> ProcessoLocal {
    std::env::current_exe()
        .map(ProcessoLocal::com_executavel)
        .unwrap_or_default()
}

/// Inicia o cliente do plano já verificado.
pub fn abrir(plano: &Plano) -> Result<Aberto, JogoError> {
    caso::abrir(&processo_local(), plano)
}

/// Caminho completo da fachada e dos testes: planejar → abrir.
pub fn iniciar(dir: &Path, exe: &str, extras: &[String]) -> Result<Aberto, JogoError> {
    caso::iniciar(&ArquivoLocal, &processo_local(), dir, exe, extras)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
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
