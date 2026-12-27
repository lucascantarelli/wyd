use super::*;

fn env_fixture() -> BTreeMap<String, String> {
    parsear_env(concat!(
        "# comentário\n",
        "WYD_SERVER_LOGIN_USER=teste01\n",
        "WYD_SERVER_LOGIN_PASSWORD=senha-fixture-1\n",
        "export WYD_SERVER_LOGIN_PIN=\"4321\" # PIN de teste\n",
        "WYD_ADMIN_ACCOUNTS=[\"gm-um\",\"gm-dois\"]\n",
        "WYD_ADMIN_ACCOUNTS_PASSWORD='senha-fixture-2'\n",
        "WYD_ADMIN_ACCOUNTS_PIN=9876 # comentário inline\n",
    ))
    .expect("env")
}

#[test]
fn le_variaveis_com_aspas_export_e_comentario() {
    let env = env_fixture();
    assert_eq!(env.get(VAR_USUARIO).map(String::as_str), Some("teste01"));
    assert_eq!(
        env.get(VAR_SENHA).map(String::as_str),
        Some("senha-fixture-1")
    );
    assert_eq!(env.get(VAR_PIN).map(String::as_str), Some("4321"));
    assert_eq!(
        env.get(VAR_ADMIN_PASSWORD).map(String::as_str),
        Some("senha-fixture-2")
    );
    assert_eq!(env.get(VAR_ADMIN_PIN).map(String::as_str), Some("9876"));
}

#[test]
fn monta_contas_na_ordem_do_env() {
    let contas = contas_do_env(&env_fixture()).expect("contas");
    let logins: Vec<&str> = contas.iter().map(|conta| conta.login.as_str()).collect();
    assert_eq!(logins, ["teste01", "gm-um", "gm-dois"]);
    assert_eq!(contas[0].senha, "senha-fixture-1");
    assert_eq!(contas[0].pin, "4321");
    assert_eq!(contas[1].senha, "senha-fixture-2");
    assert_eq!(contas[1].pin, "9876");
    assert_eq!(contas[2].senha, "senha-fixture-2");
    assert_eq!(contas[2].pin, "9876");
}

#[test]
fn rejeita_login_duplicado_invalido_json_e_pin_ausente() {
    let mut env = env_fixture();
    env.insert(VAR_ADMIN_ACCOUNTS.to_string(), "[\"TESTE01\"]".to_string());
    let erro = contas_do_env(&env).expect_err("duplicata");
    assert!(erro.contains("duplicado"), "{erro}");

    let mut env = env_fixture();
    env.insert(VAR_USUARIO.to_string(), "a:b".to_string());
    let erro = contas_do_env(&env).expect_err("login inválido");
    assert!(erro.contains("inválido"), "{erro}");

    let mut env = env_fixture();
    env.insert(VAR_ADMIN_ACCOUNTS.to_string(), "nao-e-json".to_string());
    let erro = contas_do_env(&env).expect_err("json inválido");
    assert!(erro.contains("JSON"), "{erro}");

    let mut env = env_fixture();
    env.remove(VAR_PIN);
    let erro = contas_do_env(&env).expect_err("PIN ausente");
    assert!(erro.contains(VAR_PIN), "{erro}");

    let mut env = env_fixture();
    env.insert(VAR_PIN.to_string(), "123".to_string());
    let erro = contas_do_env(&env).expect_err("PIN curto");
    assert!(erro.contains("4 a 6"), "{erro}");
}

#[test]
fn gera_hash_que_confere_com_a_senha_do_env() {
    let contas = contas_do_env(&env_fixture()).expect("contas");
    let conteudo = gerar_conteudo(&contas).expect("conteúdo");
    assert_eq!(conteudo.lines().count(), 3);
    let fonte = Contas::de_texto(&conteudo).expect("fonte");
    assert_eq!(FonteContas::total(&fonte), 3);
    for conta in &contas {
        assert!(
            FonteContas::conferir(&fonte, &conta.login, conta.senha.as_bytes()).is_ok(),
            "senha do .env deveria autenticar {}",
            conta.login
        );
        assert_eq!(
            FonteContas::conferir_pin(&fonte, &conta.login, conta.pin.as_bytes()),
            Ok(ResultadoPin::Conferido),
            "PIN do .env deveria conferir em {}",
            conta.login
        );
    }
    assert!(FonteContas::conferir(&fonte, "teste01", b"senha-errada").is_err());
    assert!(!conteudo.contains("senha-fixture"));
    assert!(!conteudo.lines().any(|linha| linha.contains(":4321:")));
    assert!(!conteudo.lines().any(|linha| linha.contains(":9876:")));
}
