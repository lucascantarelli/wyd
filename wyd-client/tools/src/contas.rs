//! Gera e confere os arquivos de contas do CPSock a partir do `.env`.
//!
//! O CPSock usa `login:senha_hash:pin_hash` (`argon2id` nos dois hashes). O comando lê as
//! credenciais de `WYD_SERVER_LOGIN_USER`/`WYD_SERVER_LOGIN_PASSWORD`/`WYD_SERVER_LOGIN_PIN` e
//! `WYD_ADMIN_ACCOUNTS`/`WYD_ADMIN_ACCOUNTS_PASSWORD`/`WYD_ADMIN_ACCOUNTS_PIN` no `.env` e grava
//! o mesmo conteúdo em `contas.seed` e `contas.dev`; senha e PIN nunca são escritos em claro nem
//! logados. O handler `_MSG_AccountSecure` (`0x0FDE`) valida o PIN contra esse hash.

use std::collections::{BTreeMap, HashSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};

use wyd_server::adaptador::saida::arquivo::{hash_de_pin, hash_de_senha, Contas};
use wyd_server::dominio::login::normalizar_login;
use wyd_server::dominio::pin::ResultadoPin;
use wyd_server::porta::contas::FonteContas;

/// Nome padrão do arquivo de ambiente lido pelo comando.
pub const ENV_PADRAO: &str = ".env";
/// Nome do arquivo de declaração lido pelo bootstrap do CPSock.
pub const ARQUIVO_SEED: &str = "contas.seed";
/// Nome do arquivo de contas consumido pelo CPSock.
pub const ARQUIVO_DEV: &str = "contas.dev";

const VAR_USUARIO: &str = "WYD_SERVER_LOGIN_USER";
const VAR_SENHA: &str = "WYD_SERVER_LOGIN_PASSWORD";
const VAR_PIN: &str = "WYD_SERVER_LOGIN_PIN";
const VAR_ADMIN_ACCOUNTS: &str = "WYD_ADMIN_ACCOUNTS";
const VAR_ADMIN_PASSWORD: &str = "WYD_ADMIN_ACCOUNTS_PASSWORD";
const VAR_ADMIN_PIN: &str = "WYD_ADMIN_ACCOUNTS_PIN";

struct Conta {
    login: String,
    senha: String,
    pin: String,
}

impl fmt::Debug for Conta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Conta")
            .field("login", &self.login)
            .field("senha", &"<omitida>")
            .field("pin", &"<omitido>")
            .finish()
    }
}

/// Remove comentário inline de valor sem aspas (`valor # comentário`).
fn cortar_comentario(valor: &str) -> &str {
    let mut anterior_espaco = false;
    for (indice, caractere) in valor.char_indices() {
        if caractere == '#' && (indice == 0 || anterior_espaco) {
            return valor[..indice].trim_end();
        }
        anterior_espaco = caractere.is_whitespace();
    }
    valor
}

/// Interpreta o `.env` em pares `chave=valor`, aceitando `export`, aspas e comentários.
fn parsear_env(texto: &str) -> Result<BTreeMap<String, String>, String> {
    let mut mapa = BTreeMap::new();
    for (indice, linha) in texto.lines().enumerate() {
        let numero = indice + 1;
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let linha = linha.strip_prefix("export ").map_or(linha, str::trim_start);
        let (chave, valor) = linha
            .split_once('=')
            .ok_or_else(|| format!("linha {numero} do .env sem '='"))?;
        let chave = chave.trim();
        if chave.is_empty() {
            return Err(format!("linha {numero} do .env sem nome de variável"));
        }
        let valor = valor.trim();
        let valor = if let Some(resto) = valor.strip_prefix('"') {
            let fim = resto
                .find('"')
                .ok_or_else(|| format!("aspas duplas sem fechamento na linha {numero} do .env"))?;
            &resto[..fim]
        } else if let Some(resto) = valor.strip_prefix('\'') {
            let fim = resto
                .find('\'')
                .ok_or_else(|| format!("aspas simples sem fechamento na linha {numero} do .env"))?;
            &resto[..fim]
        } else {
            cortar_comentario(valor)
        };
        mapa.insert(chave.to_string(), valor.to_string());
    }
    Ok(mapa)
}

fn obrigatorio<'a>(env: &'a BTreeMap<String, String>, chave: &str) -> Result<&'a str, String> {
    env.get(chave)
        .map(String::as_str)
        .filter(|valor| !valor.is_empty())
        .ok_or_else(|| format!("{chave} ausente ou vazio no .env"))
}

fn validar_pin(env: &BTreeMap<String, String>, chave: &str) -> Result<String, String> {
    let pin = obrigatorio(env, chave)?;
    if !(4..=6).contains(&pin.len()) || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!(
            "{chave} deve conter de 4 a 6 dígitos ASCII no .env"
        ));
    }
    Ok(pin.to_string())
}

fn login_valido(login: &str) -> bool {
    !login.is_empty()
        && login.len() <= 16
        && login.trim() == login
        && !login.chars().any(|c| c == ':' || c.is_control())
}

fn contas_do_env(env: &BTreeMap<String, String>) -> Result<Vec<Conta>, String> {
    let usuario = obrigatorio(env, VAR_USUARIO)?.to_string();
    if !login_valido(&usuario) {
        return Err(format!(
            "{VAR_USUARIO} inválido no .env (até 16 bytes, sem ':' nem controle)"
        ));
    }
    let senha = obrigatorio(env, VAR_SENHA)?.to_string();
    let pin = validar_pin(env, VAR_PIN)?;

    let lista = obrigatorio(env, VAR_ADMIN_ACCOUNTS)?;
    let admins: Vec<String> = serde_json::from_str(lista)
        .map_err(|erro| format!("{VAR_ADMIN_ACCOUNTS} deve ser lista JSON de logins: {erro}"))?;
    if admins.is_empty() || admins.len() > 5 {
        return Err(format!("{VAR_ADMIN_ACCOUNTS} deve ter de 1 a 5 logins"));
    }
    let senha_admin = obrigatorio(env, VAR_ADMIN_PASSWORD)?.to_string();
    let pin_admin = validar_pin(env, VAR_ADMIN_PIN)?;

    let mut contas = Vec::with_capacity(1 + admins.len());
    let mut vistos = HashSet::new();
    for (login, senha_conta, pin_conta) in
        std::iter::once((usuario.as_str(), senha.as_str(), pin.as_str())).chain(
            admins
                .iter()
                .map(|login| (login.as_str(), senha_admin.as_str(), pin_admin.as_str())),
        )
    {
        if !login_valido(login) {
            return Err(format!(
                "login inválido no .env: {login:?} (até 16 bytes, sem ':' nem controle)"
            ));
        }
        if !vistos.insert(normalizar_login(login)) {
            return Err(format!("login duplicado no .env: {login}"));
        }
        contas.push(Conta {
            login: login.to_string(),
            senha: senha_conta.to_string(),
            pin: pin_conta.to_string(),
        });
    }
    Ok(contas)
}

fn gerar_conteudo(contas: &[Conta]) -> Result<String, String> {
    let mut saida = String::new();
    for conta in contas {
        let hash = hash_de_senha(&conta.senha)
            .map_err(|erro| format!("falha ao gerar hash de {}: {erro}", conta.login))?;
        let pin_hash = hash_de_pin(&conta.pin)
            .map_err(|erro| format!("falha ao gerar hash de PIN de {}: {erro}", conta.login))?;
        let _ = writeln!(saida, "{}:{hash}:{pin_hash}", conta.login);
    }
    Ok(saida)
}

fn escrever_contas(dir: &Path, conteudo: &str) -> Result<(PathBuf, PathBuf), String> {
    fs::create_dir_all(dir).map_err(|erro| {
        format!(
            "não foi possível criar o diretório {}: {erro}",
            dir.display()
        )
    })?;
    let seed = dir.join(ARQUIVO_SEED);
    let dev = dir.join(ARQUIVO_DEV);
    for caminho in [&seed, &dev] {
        fs::write(caminho, conteudo)
            .map_err(|erro| format!("não foi possível escrever {}: {erro}", caminho.display()))?;
    }
    Ok((seed, dev))
}

fn verificar_arquivo(caminho: &Path, contas: &[Conta]) -> Result<usize, String> {
    let texto = fs::read_to_string(caminho)
        .map_err(|erro| format!("não foi possível ler {}: {erro}", caminho.display()))?;
    let fonte = Contas::de_texto(&texto)
        .map_err(|erro| format!("{} inválido: {erro}", caminho.display()))?;
    let total = FonteContas::total(&fonte);
    if total != contas.len() {
        return Err(format!(
            "{} tem {total} conta(s), esperado {}",
            caminho.display(),
            contas.len()
        ));
    }
    for conta in contas {
        FonteContas::conferir(&fonte, &conta.login, conta.senha.as_bytes()).map_err(|recusa| {
            format!(
                "{} recusou {}: {}",
                caminho.display(),
                conta.login,
                recusa.como_str()
            )
        })?;
        match FonteContas::conferir_pin(&fonte, &conta.login, conta.pin.as_bytes()) {
            Ok(ResultadoPin::Conferido) => {}
            Ok(outro) => {
                return Err(format!(
                    "{} não conferiu o PIN de {} (resultado={})",
                    caminho.display(),
                    conta.login,
                    outro.como_str()
                ));
            }
            Err(erro) => {
                return Err(format!(
                    "{} recusou o PIN de {}: {}",
                    caminho.display(),
                    conta.login,
                    erro.como_str()
                ));
            }
        }
    }
    Ok(total)
}

/// Executa `contas --env <arquivo> --out-dir <diretório> [--check]`.
pub fn executar(args: &[String]) -> Result<(), String> {
    if args.iter().any(|a| a == "--env") && super::flag(args, "--env").is_none() {
        return Err("contas: --env exige <arquivo>".into());
    }
    let env_path = PathBuf::from(super::flag(args, "--env").unwrap_or_else(|| ENV_PADRAO.into()));
    let out_dir =
        PathBuf::from(super::flag(args, "--out-dir").ok_or("contas exige --out-dir <diretório>")?);
    let conferir = args.iter().any(|a| a == "--check");
    let texto = fs::read_to_string(&env_path)
        .map_err(|erro| format!("não foi possível ler {}: {erro}", env_path.display()))?;
    let env = parsear_env(&texto)?;
    let contas = contas_do_env(&env)?;

    if conferir {
        for nome in [ARQUIVO_SEED, ARQUIVO_DEV] {
            let caminho = out_dir.join(nome);
            let total = verificar_arquivo(&caminho, &contas)?;
            println!("contas_ok arquivo={} contas={total}", caminho.display());
        }
        return Ok(());
    }

    let conteudo = gerar_conteudo(&contas)?;
    let (seed, dev) = escrever_contas(&out_dir, &conteudo)?;
    let logins: Vec<&str> = contas.iter().map(|conta| conta.login.as_str()).collect();
    println!(
        "contas_geradas contas={} logins={} seed={} dev={}",
        contas.len(),
        logins.join(","),
        seed.display(),
        dev.display()
    );
    Ok(())
}

#[cfg(test)]
mod testes {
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
}
