//! Entradas do processo: identidade do canal, endereço das sondas e saídas de linha de comando.

use std::env;
use std::process::ExitCode;

use crate::adaptador::entrada::http::saude;
use crate::dominio::canal::{Canal, FeatureFlags, FEATURE_GM_COMMANDS};
use crate::dominio::canal_regras::PapelDoCanal;

/// Bind do login CPSock com o padrão de desenvolvimento.
pub(super) struct Login {
    /// Bind TCP do CPSock (`WYD_SERVER_CPSOCK_BIND`).
    pub(super) bind: String,
}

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

/// Feature flags do processo, lidas de `WYD_SERVER_FEATURES` e de
/// `WYD_SERVER_GM_COMMANDS` (`1`/`true`/`on` liga a flag de teste `gm-commands`).
pub(super) fn flags_do_ambiente() -> FeatureFlags {
    let mut raw = env::var("WYD_SERVER_FEATURES").unwrap_or_default();
    if env::var("WYD_SERVER_GM_COMMANDS").is_ok_and(|valor| {
        matches!(
            valor.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "on" | "yes"
        )
    }) {
        if !raw.trim().is_empty() {
            raw.push(',');
        }
        raw.push_str(FEATURE_GM_COMMANDS);
    }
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

/// `--hash-senha <senha>` imprime o hash Argon2id e encerra.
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

/// Bind do login CPSock; a autenticação lê `game.account` no PostgreSQL.
pub(super) fn login_do_ambiente() -> Login {
    Login {
        bind: env::var("WYD_SERVER_CPSOCK_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8281")),
    }
}

/// Chave HMAC compartilhada para o token de troca de canal (`WYD_SERVER_CROSSOVER_KEY`).
pub(super) const CHAVE_DE_TROCA_ENV: &str = "WYD_SERVER_CROSSOVER_KEY";
/// Papel sobrescrito do canal (`WYD_SERVER_CHANNEL_ROLE`).
pub(super) const PAPEL_DO_CANAL_ENV: &str = "WYD_SERVER_CHANNEL_ROLE";

/// Chave de troca do ambiente; vazia ou ausente desliga a troca de canal.
pub(super) fn chave_de_troca_do_ambiente() -> Option<String> {
    chave_de_troca_de(env::var(CHAVE_DE_TROCA_ENV).ok())
}

fn chave_de_troca_de(valor: Option<String>) -> Option<String> {
    valor
        .map(|texto| texto.trim().to_owned())
        .filter(|texto| !texto.is_empty())
}

/// Papel sobrescrito do canal; valor desconhecido é ignorado.
pub(super) fn papel_sobrescrito_do_ambiente() -> Option<PapelDoCanal> {
    papel_sobrescrito_de(env::var(PAPEL_DO_CANAL_ENV).ok())
}

fn papel_sobrescrito_de(valor: Option<String>) -> Option<PapelDoCanal> {
    valor.and_then(|texto| PapelDoCanal::de_texto(&texto))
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
    fn le_chave_e_papel_do_ambiente_sem_expor_valor() {
        assert_eq!(
            chave_de_troca_de(Some("  segredo-de-teste  ".into())),
            Some(String::from("segredo-de-teste"))
        );
        assert_eq!(chave_de_troca_de(Some("   ".into())), None);
        assert_eq!(chave_de_troca_de(None), None);
        assert_eq!(
            papel_sobrescrito_de(Some("VERDE".into())),
            Some(PapelDoCanal::Verde)
        );
        assert_eq!(papel_sobrescrito_de(Some("pvp".into())), None);
        assert_eq!(papel_sobrescrito_de(None), None);
    }

    #[test]
    fn argumento_desconhecido_nao_e_sonda() {
        assert_eq!(sonda_em(["--outro".into()]), None);
        assert_eq!(sonda_em(Vec::<String>::new()), None);
    }
}
