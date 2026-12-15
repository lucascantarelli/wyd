//! Arquivo de contas de desenvolvimento do login CPSock.
//!
//! O binário prepara o arquivo `login:hash-argon2id` no start quando o login está ligado: se o
//! caminho já existe e não está vazio, ele é usado sem alteração; se não existe, a conta de dev
//! vem de `WYD_SERVER_LOGIN_USER`/`WYD_SERVER_LOGIN_PASSWORD` e só o hash é gravado. Nunca entra
//! senha em claro no arquivo nem em log.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::adaptador::saida::arquivo::hash_de_senha;
use crate::dominio::canal::{FeatureFlags, FEATURE_LOGIN};

use super::configuracao::{Credenciais, Login, SENHA_ENV, USUARIO_ENV};

/// Estado do arquivo de contas depois da preparação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Estado {
    Existentes,
    Geradas,
}

/// Prepara o arquivo de contas quando o login está ligado, sem sobrescrever um arquivo existente.
///
/// # Errors
///
/// Devolve a linha `event=fatal ...` quando o arquivo existente está vazio, falta credencial de
/// desenvolvimento ou o hash/escrita falha; o chamador registra a linha e mantém o login desligado.
pub(super) fn preparar(
    flags: &FeatureFlags,
    login: &Login,
    credenciais: &Credenciais,
) -> Result<(), String> {
    if !flags.is_enabled(FEATURE_LOGIN) {
        return Ok(());
    }
    let usuario = &credenciais.usuario;
    let senha = &credenciais.senha;
    match garantir_arquivo(Path::new(&login.contas), usuario, senha)? {
        Estado::Existentes => eprintln!(
            "event=info motivo=contas_existentes arquivo={}",
            login.contas
        ),
        Estado::Geradas => eprintln!(
            "event=info motivo=contas_geradas arquivo={} usuario={usuario}",
            login.contas
        ),
    }
    Ok(())
}

fn garantir_arquivo(caminho: &Path, usuario: &str, senha: &str) -> Result<Estado, String> {
    if caminho.exists() {
        let metadata = fs::metadata(caminho).map_err(|erro| {
            format!(
                "event=fatal motivo=contas_ilegiveis arquivo={} erro={erro}",
                caminho.display()
            )
        })?;
        if !metadata.is_file() {
            return Err(format!(
                "event=fatal motivo=contas_invalidas arquivo={}",
                caminho.display()
            ));
        }
        if metadata.len() == 0 {
            return Err(format!(
                "event=fatal motivo=contas_vazias arquivo={}",
                caminho.display()
            ));
        }
        return Ok(Estado::Existentes);
    }

    if usuario.is_empty() || senha.is_empty() {
        return Err(format!(
            "event=fatal motivo=credencial_ausente variaveis={USUARIO_ENV},{SENHA_ENV}"
        ));
    }
    if !usuario_valido(usuario) {
        return Err("event=fatal motivo=usuario_invalido".to_string());
    }
    let hash =
        hash_de_senha(senha).map_err(|erro| format!("event=fatal motivo=hash erro={erro}"))?;
    if !hash.starts_with("$argon2id$") {
        return Err("event=fatal motivo=hash_invalido".to_string());
    }

    if let Some(pai) = caminho.parent() {
        if !pai.as_os_str().is_empty() {
            fs::create_dir_all(pai).map_err(|erro| {
                format!(
                    "event=fatal motivo=contas_escrita arquivo={} erro={erro}",
                    caminho.display()
                )
            })?;
        }
    }
    escrever_temporario(caminho, &format!("{usuario}:{hash}\n"))?;
    Ok(Estado::Geradas)
}

fn usuario_valido(usuario: &str) -> bool {
    !usuario.is_empty()
        && usuario.len() <= 16
        && !usuario.chars().any(|c| c == ':' || c.is_control())
}

fn temporario_de(caminho: &Path) -> PathBuf {
    let nome = caminho
        .file_name()
        .and_then(|nome| nome.to_str())
        .unwrap_or("contas.dev");
    caminho.with_file_name(format!(".{nome}.tmp"))
}

fn escrever_temporario(caminho: &Path, conteudo: &str) -> Result<(), String> {
    let temporario = temporario_de(caminho);
    let resultado = (|| -> std::io::Result<()> {
        let mut opcoes = OpenOptions::new();
        opcoes.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opcoes.mode(0o600);
        }
        let mut arquivo = opcoes.open(&temporario)?;
        arquivo.write_all(conteudo.as_bytes())?;
        arquivo.sync_all()?;
        Ok(())
    })();
    if let Err(erro) = resultado {
        let _ = fs::remove_file(&temporario);
        return Err(format!(
            "event=fatal motivo=contas_escrita arquivo={} erro={erro}",
            caminho.display()
        ));
    }
    fs::rename(&temporario, caminho).map_err(|erro| {
        let _ = fs::remove_file(&temporario);
        format!(
            "event=fatal motivo=contas_escrita arquivo={} erro={erro}",
            caminho.display()
        )
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::adaptador::saida::arquivo::Contas;
    use crate::porta::contas::FonteContas;
    use std::env;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static SEQ: AtomicUsize = AtomicUsize::new(0);

    struct Pasta(PathBuf);

    impl Pasta {
        fn nova() -> Self {
            let numero = SEQ.fetch_add(1, Ordering::Relaxed);
            let caminho =
                env::temp_dir().join(format!("wyd-server-contas-{}-{numero}", std::process::id()));
            let _ = fs::remove_dir_all(&caminho);
            fs::create_dir_all(&caminho).expect("pasta temporária");
            Self(caminho)
        }

        fn contas(&self) -> PathBuf {
            self.0.join("contas.dev")
        }
    }

    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn cria_arquivo_com_hash_argon2id_e_sem_senha_em_claro() {
        let pasta = Pasta::nova();
        let caminho = pasta.contas();
        assert!(matches!(
            garantir_arquivo(&caminho, "teste01", "senha-secreta"),
            Ok(Estado::Geradas)
        ));
        let texto = fs::read_to_string(&caminho).expect("arquivo gerado");
        assert!(texto.starts_with("teste01:$argon2id$"), "{texto}");
        assert!(!texto.contains("senha-secreta"), "{texto}");
        let fonte = Contas::de_arquivo(&caminho).expect("fonte");
        let autenticada = fonte
            .conferir("teste01", b"senha-secreta\0")
            .expect("conta gerada autentica");
        assert_eq!(autenticada.login(), "teste01");
        assert!(!temporario_de(&caminho).exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = fs::metadata(&caminho)
                .expect("metadata")
                .permissions()
                .mode();
            assert_eq!(modo & 0o077, 0, "arquivo de contas deve ser privado");
        }
    }

    #[test]
    fn preserva_arquivo_existente_sem_sobrescrever() {
        let pasta = Pasta::nova();
        let caminho = pasta.contas();
        fs::write(&caminho, "existente\n").expect("arquivo prévio");
        assert!(matches!(
            garantir_arquivo(&caminho, "teste01", "outra"),
            Ok(Estado::Existentes)
        ));
        assert_eq!(
            fs::read_to_string(&caminho).expect("conteúdo"),
            "existente\n"
        );
    }

    #[test]
    fn arquivo_vazio_falha() {
        let pasta = Pasta::nova();
        let caminho = pasta.contas();
        fs::write(&caminho, "").expect("arquivo vazio");
        let erro = garantir_arquivo(&caminho, "teste01", "senha").expect_err("deve falhar");
        assert!(erro.contains("motivo=contas_vazias"), "{erro}");
    }

    #[test]
    fn credencial_ausente_falha_sem_criar_arquivo() {
        let pasta = Pasta::nova();
        for (indice, (usuario, senha)) in [("", "senha"), ("teste01", "")].into_iter().enumerate() {
            let caminho = pasta.0.join(format!("contas-{indice}.dev"));
            let erro = garantir_arquivo(&caminho, usuario, senha).expect_err("deve falhar");
            assert!(erro.contains("motivo=credencial_ausente"), "{erro}");
            assert!(!caminho.exists());
        }
    }

    #[test]
    fn usuario_invalido_falha() {
        let pasta = Pasta::nova();
        let caminho = pasta.contas();
        for usuario in ["com:dois", "linha\nquebrada", "12345678901234567"] {
            let erro = garantir_arquivo(&caminho, usuario, "senha").expect_err("deve falhar");
            assert!(erro.contains("motivo=usuario_invalido"), "{erro}");
            assert!(!caminho.exists());
        }
    }

    #[test]
    fn preparar_respeita_flag_de_login() {
        let pasta = Pasta::nova();
        let caminho = pasta.contas();
        let login = Login {
            bind: "127.0.0.1:0".to_string(),
            contas: caminho.to_string_lossy().into_owned(),
        };
        let credenciais = Credenciais {
            usuario: "teste01".to_string(),
            senha: "senha-secreta".to_string(),
        };
        let desligado = FeatureFlags::with_tokens(&["-login"]);
        assert!(preparar(&desligado, &login, &credenciais).is_ok());
        assert!(!caminho.exists());

        let ligado = FeatureFlags::with_tokens(&["login"]);
        assert!(preparar(&ligado, &login, &credenciais).is_ok());
        let texto = fs::read_to_string(&caminho).expect("arquivo gerado");
        assert!(texto.starts_with("teste01:$argon2id$"), "{texto}");
        assert!(!texto.contains("senha-secreta"), "{texto}");
    }
}
