//! Configuração do listener TLS do controle administrativo (`ADR-OPS-0022`).

use std::env;
use std::path::PathBuf;

use crate::dominio::canal::Canal;

/// Caminhos e bind do controle TLS lidos do ambiente.
pub(super) struct ConfigControleTls {
    pub(super) bind: String,
    pub(super) cert: PathBuf,
    pub(super) key: PathBuf,
    pub(super) ca: PathBuf,
}

/// Bind do controle TLS (`WYD_SERVER_CONTROL_BIND`).
pub(super) const BIND_ENV: &str = "WYD_SERVER_CONTROL_BIND";
/// Certificado do servidor (`WYD_SERVER_CONTROL_TLS_CERT`).
pub(super) const CERT_ENV: &str = "WYD_SERVER_CONTROL_TLS_CERT";
/// Chave privada do servidor (`WYD_SERVER_CONTROL_TLS_KEY`).
pub(super) const KEY_ENV: &str = "WYD_SERVER_CONTROL_TLS_KEY";
/// CA que assina os certificados de cliente (`WYD_SERVER_CONTROL_TLS_CA`).
pub(super) const CA_ENV: &str = "WYD_SERVER_CONTROL_TLS_CA";

/// Lê bind e material TLS; ausência de certificado, chave ou CA é erro de boot.
pub(super) fn do_ambiente(canal: &Canal) -> Result<ConfigControleTls, String> {
    let bind = env::var(BIND_ENV)
        .ok()
        .map(|valor| valor.trim().to_owned())
        .filter(|valor| !valor.is_empty())
        .unwrap_or_else(|| canal.bind_controle_padrao());
    Ok(ConfigControleTls {
        bind,
        cert: caminho_obrigatorio(CERT_ENV)?,
        key: caminho_obrigatorio(KEY_ENV)?,
        ca: caminho_obrigatorio(CA_ENV)?,
    })
}

fn caminho_obrigatorio(variavel: &str) -> Result<PathBuf, String> {
    match env::var(variavel) {
        Ok(valor) if !valor.trim().is_empty() => Ok(PathBuf::from(valor.trim())),
        _ => Err(format!("{variavel} ausente")),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bind_padrao_do_controle_segue_o_canal() {
        let canal = Canal::novo(1, 1).expect("canal");
        assert_eq!(canal.bind_controle_padrao(), "127.0.0.1:7111");
        assert_eq!(
            Canal::novo(1, 2).expect("canal").bind_controle_padrao(),
            "127.0.0.1:7112"
        );
    }
}
