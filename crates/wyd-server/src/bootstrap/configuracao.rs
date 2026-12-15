//! Entradas do processo: identidade do canal, endereço das sondas e saídas de linha de comando.

use std::env;
use std::process::ExitCode;

use crate::adaptador::entrada::http::saude;
use crate::dominio::canal::{Canal, FeatureFlags};

/// Bind do login CPSock e arquivo de contas, cada um com o seu padrão de desenvolvimento.
pub(super) struct Login {
    /// Bind TCP do CPSock (`WYD_SERVER_CPSOCK_BIND`).
    pub(super) bind: String,
    /// Arquivo `login:hash-argon2id` (`WYD_SERVER_ACCOUNTS`).
    pub(super) contas: String,
}

/// Credenciais de desenvolvimento lidas do ambiente para preparar o arquivo de contas.
pub(super) struct Credenciais {
    /// Login da conta de dev (`WYD_SERVER_LOGIN_USER`).
    pub(super) usuario: String,
    /// Senha da conta de dev (`WYD_SERVER_LOGIN_PASSWORD`); só o hash é gravado.
    pub(super) senha: String,
}

/// Nomes das variáveis de credencial de desenvolvimento.
pub(super) const USUARIO_ENV: &str = "WYD_SERVER_LOGIN_USER";
pub(super) const SENHA_ENV: &str = "WYD_SERVER_LOGIN_PASSWORD";

/// Canal da instância, lido de `WYD_SERVER_GROUP_ID` e `WYD_SERVER_CHANNEL`.
pub(super) fn canal_do_ambiente() -> Result<Canal, ExitCode> {
    let resultado = (|| {
        let group_id = ler_i16("WYD_SERVER_GROUP_ID", 1)?;
        let channel = ler_i16("WYD_SERVER_CHANNEL", 1)?;
        Canal::novo(group_id, channel)
    })();
    resultado.map_err(|erro| {
        eprintln!("event=fatal motivo=canal_invalido erro={erro}");
        ExitCode::FAILURE
    })
}

/// Feature flags do processo, lidas de `WYD_SERVER_FEATURES`.
pub(super) fn flags_do_ambiente() -> FeatureFlags {
    let raw = env::var("WYD_SERVER_FEATURES").unwrap_or_default();
    FeatureFlags::de_texto(&raw)
}

fn ler_i16(var: &str, padrao: i16) -> Result<i16, String> {
    match env::var(var) {
        Ok(valor) if !valor.trim().is_empty() => valor
            .parse()
            .map_err(|_| format!("{var} precisa ser um número")),
        _ => Ok(padrao),
    }
}

/// Bind das sondas: `WYD_SERVER_HEALTH_BIND` ou o padrão do canal.
pub(super) fn endereco_de_saude(canal: &Canal) -> String {
    env::var("WYD_SERVER_HEALTH_BIND").unwrap_or_else(|_| canal.bind_padrao())
}

/// Tipo de sonda de linha de comando do processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sonda {
    /// `--health`: processo vivo (`/health`).
    Health,
    /// `--ready`: pronto para atender (`/ready`).
    Ready,
}

/// Sonda pedida nos argumentos; `--health` ou `--ready`.
pub(super) fn sonda_pedida() -> Option<Sonda> {
    sonda_em(env::args().skip(1))
}

fn sonda_em<I>(argumentos: I) -> Option<Sonda>
where
    I: IntoIterator<Item = String>,
{
    argumentos
        .into_iter()
        .find_map(|argumento| match argumento.as_str() {
            "--health" => Some(Sonda::Health),
            "--ready" => Some(Sonda::Ready),
            _ => None,
        })
}

/// Consulta a sonda no endereço já resolvido; qualquer resposta que não seja `true` reprova.
///
/// Quando o bind é `0.0.0.0`, a conexão de destino usa `127.0.0.1` — `alvo_sonda` cuida disso.
pub(super) fn sondar(sonda: Sonda, endereco: &str) -> Result<(), ExitCode> {
    let alvo = saude::alvo_sonda(endereco);
    let resposta = match sonda {
        Sonda::Health => saude::sondar(&alvo),
        Sonda::Ready => saude::sondar_prontidao(&alvo),
    };
    match resposta {
        Ok(true) => Ok(()),
        _ => Err(ExitCode::FAILURE),
    }
}

/// `--hash-senha <senha>` imprime o hash para o arquivo de contas e encerra.
pub(super) fn imprimir_hash(senha: &str) -> Result<(), ExitCode> {
    match crate::adaptador::saida::arquivo::hash_de_senha(senha) {
        Ok(hash) => {
            println!("{hash}");
            Ok(())
        }
        Err(erro) => {
            eprintln!("event=fatal motivo=hash erro={erro}");
            Err(ExitCode::FAILURE)
        }
    }
}

/// Bind do login CPSock e arquivo de contas; o login autentica contra este arquivo.
pub(super) fn login_do_ambiente() -> Login {
    Login {
        bind: env::var("WYD_SERVER_CPSOCK_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8281")),
        contas: env::var("WYD_SERVER_ACCOUNTS")
            .unwrap_or_else(|_| String::from("crates/wyd-server/contas.dev")),
    }
}

/// Credenciais de desenvolvimento; vazias fazem o preparo falhar com `credencial_ausente`.
pub(super) fn credenciais_do_ambiente() -> Credenciais {
    Credenciais {
        usuario: env::var(USUARIO_ENV).unwrap_or_default(),
        senha: env::var(SENHA_ENV).unwrap_or_default(),
    }
}

/// Bind das métricas Prometheus.
pub(super) fn metricas_do_ambiente() -> String {
    env::var("WYD_SERVER_METRICS_BIND").unwrap_or_else(|_| String::from("127.0.0.1:9898"))
}

/// Bind do canal de jogo (TCP do cliente).
pub(super) fn game_do_ambiente() -> String {
    env::var("WYD_SERVER_GAME_BIND").unwrap_or_else(|_| String::from("127.0.0.1:7200"))
}

/// Valor de `--flag <valor>` nos argumentos do processo.
pub(super) fn argumento(flag: &str) -> Option<String> {
    let mut args = env::args().skip(1);
    while let Some(argumento) = args.next() {
        if argumento == flag {
            return args.next();
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_sondas_health_e_ready() {
        assert_eq!(sonda_em(["--health".into()]), Some(Sonda::Health));
        assert_eq!(sonda_em(["--ready".into()]), Some(Sonda::Ready));
    }

    #[test]
    fn argumento_desconhecido_nao_e_sonda() {
        assert_eq!(sonda_em(["--outro".into()]), None);
        assert_eq!(sonda_em(Vec::<String>::new()), None);
    }
}
