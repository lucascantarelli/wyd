use super::*;
use crate::adaptador::saida::arquivo::{hash_de_senha, Contas};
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
        garantir_arquivo(&caminho, "teste01", "senha-secreta", "4321"),
        Ok(Estado::Geradas)
    ));
    let texto = fs::read_to_string(&caminho).expect("arquivo gerado");
    assert!(texto.starts_with("teste01:$argon2id$"), "{texto}");
    assert_eq!(texto.trim().split(':').count(), 3, "senha e PIN em hash");
    assert!(!texto.contains("senha-secreta"), "{texto}");
    assert!(!texto.contains("4321"), "{texto}");
    let fonte = Contas::de_arquivo(&caminho).expect("fonte");
    let autenticada = fonte
        .conferir("teste01", b"senha-secreta\0")
        .expect("conta gerada autentica");
    assert_eq!(autenticada.login(), "teste01");
    assert!(fonte.pin_configurado("teste01"));
    assert_eq!(
        fonte.conferir_pin("teste01", b"4321"),
        Ok(crate::dominio::pin::ResultadoPin::Conferido)
    );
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
        garantir_arquivo(&caminho, "teste01", "outra", "4321"),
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
    let erro = garantir_arquivo(&caminho, "teste01", "senha", "").expect_err("deve falhar");
    assert!(erro.contains("motivo=contas_vazias"), "{erro}");
}

#[test]
fn credencial_ausente_falha_sem_criar_arquivo() {
    let pasta = Pasta::nova();
    for (indice, (usuario, senha)) in [("", "senha"), ("teste01", "")].into_iter().enumerate() {
        let caminho = pasta.0.join(format!("contas-{indice}.dev"));
        let erro = garantir_arquivo(&caminho, usuario, senha, "").expect_err("deve falhar");
        assert!(erro.contains("motivo=credencial_ausente"), "{erro}");
        assert!(!caminho.exists());
    }
}

#[test]
fn usuario_invalido_falha() {
    let pasta = Pasta::nova();
    let caminho = pasta.contas();
    for usuario in ["com:dois", "linha\nquebrada", "12345678901234567"] {
        let erro = garantir_arquivo(&caminho, usuario, "senha", "").expect_err("deve falhar");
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
        pin: "4321".to_string(),
        seed: None,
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

#[test]
fn cria_todas_as_contas_do_arquivo_de_contas_em_banco_limpo() {
    let pasta = Pasta::nova();
    let seed = pasta.0.join("contas.seed");
    let hash_a = hash_de_senha("senha-a").expect("hash a");
    let hash_b = hash_de_senha("senha-b").expect("hash b");
    fs::write(
        &seed,
        format!("# contas de teste\nteste01:{hash_a}\nstaff1:{hash_b}\n"),
    )
    .expect("seed");
    let caminho = pasta.contas();
    assert!(!caminho.exists(), "banco de contas limpo");

    let estado = garantir_arquivo_do_seed(&caminho, &seed).expect("cria contas");
    assert_eq!(estado, Estado::Geradas);
    let texto = fs::read_to_string(&caminho).expect("arquivo gerado");
    assert!(texto.contains("teste01:$argon2id$"), "{texto}");
    assert!(texto.contains("staff1:$argon2id$"), "{texto}");
    assert!(!texto.contains("senha-a"), "{texto}");
    assert!(!texto.contains("senha-b"), "{texto}");
    let fonte = Contas::de_arquivo(&caminho).expect("fonte");
    assert_eq!(fonte.total(), 2);
    assert_eq!(
        fonte
            .conferir("teste01", b"senha-a\0")
            .expect("conta a")
            .login(),
        "teste01"
    );
    assert_eq!(
        fonte
            .conferir("staff1", b"senha-b\0")
            .expect("conta b")
            .login(),
        "staff1"
    );
    assert!(!temporario_de(&caminho).exists());
}

#[test]
fn preparar_com_seed_cria_todas_as_contas_declaradas() {
    let pasta = Pasta::nova();
    let seed = pasta.0.join("contas.seed");
    let hash_a = hash_de_senha("senha-a").expect("hash a");
    let hash_b = hash_de_senha("senha-b").expect("hash b");
    fs::write(&seed, format!("teste01:{hash_a}\nstaff1:{hash_b}\n")).expect("seed");
    let caminho = pasta.contas();
    let login = Login {
        bind: "127.0.0.1:0".to_string(),
        contas: caminho.to_string_lossy().into_owned(),
    };
    let credenciais = Credenciais {
        usuario: String::new(),
        senha: String::new(),
        pin: String::new(),
        seed: Some(seed.to_string_lossy().into_owned()),
    };
    let ligado = FeatureFlags::with_tokens(&["login"]);
    preparar(&ligado, &login, &credenciais).expect("prepara");
    let fonte = Contas::de_arquivo(&caminho).expect("fonte");
    assert_eq!(fonte.total(), 2);
    assert!(fonte.conferir("teste01", b"senha-a\0").is_ok());
    assert!(fonte.conferir("staff1", b"senha-b\0").is_ok());
}

#[test]
fn seed_preserva_arquivo_existente_sem_sobrescrever() {
    let pasta = Pasta::nova();
    let seed = pasta.0.join("contas.seed");
    let hash = hash_de_senha("senha").expect("hash");
    fs::write(&seed, format!("teste01:{hash}\n")).expect("seed");
    let caminho = pasta.contas();
    fs::write(&caminho, "existente\n").expect("arquivo prévio");
    assert_eq!(
        garantir_arquivo_do_seed(&caminho, &seed).expect("preserva"),
        Estado::Existentes
    );
    assert_eq!(
        fs::read_to_string(&caminho).expect("conteúdo"),
        "existente\n"
    );
}

#[test]
fn seed_vazio_ou_invalido_falha_sem_criar_arquivo() {
    let pasta = Pasta::nova();
    let caminho = pasta.contas();
    let seed = pasta.0.join("contas.seed");
    fs::write(&seed, "# só comentário\n").expect("seed vazio");
    let erro = garantir_arquivo_do_seed(&caminho, &seed).expect_err("seed vazio falha");
    assert!(erro.contains("motivo=contas_seed_vazio"), "{erro}");
    assert!(!caminho.exists());

    fs::write(&seed, "teste01:nao-e-hash\n").expect("seed inválido");
    let erro = garantir_arquivo_do_seed(&caminho, &seed).expect_err("hash inválido falha");
    assert!(erro.contains("motivo=hash_invalido"), "{erro}");
    assert!(!caminho.exists());
}

#[test]
fn seed_ilegivel_falha_sem_criar_arquivo() {
    let pasta = Pasta::nova();
    let caminho = pasta.contas();
    let seed = pasta.0.join("ausente.seed");
    let erro = garantir_arquivo_do_seed(&caminho, &seed).expect_err("seed ausente falha");
    assert!(erro.contains("motivo=contas_seed_ilegivel"), "{erro}");
    assert!(!caminho.exists());
}

#[test]
fn seed_com_usuario_invalido_falha() {
    let pasta = Pasta::nova();
    let seed = pasta.0.join("contas.seed");
    let hash = hash_de_senha("senha").expect("hash");
    fs::write(&seed, format!("12345678901234567:{hash}\n")).expect("seed");
    let caminho = pasta.contas();
    let erro = garantir_arquivo_do_seed(&caminho, &seed).expect_err("usuário inválido falha");
    assert!(erro.contains("motivo=usuario_invalido"), "{erro}");
    assert!(!caminho.exists());
}
