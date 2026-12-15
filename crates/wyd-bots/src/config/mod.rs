//! Configuração validada dos bots (`RF-BOT-002`).
//!
//! O alvo é um endpoint HTTP de processo (`/health`, `/ready`); o fio de jogo continua
//! bloqueado por `LPRT-03`, então o bot não inventa handshake. O perfil de carga mora no
//! modelo de cenário e sua validação pura no domínio.

use std::net::SocketAddr;

pub use crate::modelo::cenario::PerfilCarga;

/// Endereço do servidor sob teste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alvo {
    /// Endereço TCP.
    pub endereco: SocketAddr,
}

impl Alvo {
    /// Alvo local padrão do `wyd-server`.
    #[must_use]
    pub fn local() -> Self {
        Self {
            endereco: "127.0.0.1:7100".parse().expect("endereço literal válido"),
        }
    }

    /// Alvo a partir de host:porta.
    pub fn parse(valor: &str) -> Result<Self, String> {
        let endereco = valor
            .parse::<SocketAddr>()
            .map_err(|_| format!("alvo inválido: {valor}"))?;
        Ok(Self { endereco })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfil_padrao_e_valido() {
        assert!(PerfilCarga::referencia().validar().is_ok());
        assert_eq!(PerfilCarga::referencia().validar().unwrap().conexoes, 32);
    }

    #[test]
    fn valores_invalidos_sao_recusados() {
        assert!(PerfilCarga {
            conexoes: 0,
            ..PerfilCarga::referencia()
        }
        .validar()
        .is_err());
        assert!(PerfilCarga {
            timeout_ms: 0,
            ..PerfilCarga::referencia()
        }
        .validar()
        .is_err());
    }

    #[test]
    fn alvo_parseia_loopback() {
        assert_eq!(Alvo::parse("127.0.0.1:7100").unwrap(), Alvo::local());
        assert!(Alvo::parse("sem-porta").is_err());
    }
}
