//! Configuração validada dos bots (`RF-BOT-002`).
//!
//! O alvo é um endpoint HTTP de processo (`/health`, `/ready`); o fio de jogo continua
//! bloqueado por `LPRT-03`, então o bot não inventa handshake. O perfil de carga declara
//! conexões, duração e timeout, e valores inválidos são recusados antes de abrir socket.

use std::net::SocketAddr;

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

/// Perfil de carga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerfilCarga {
    /// Conexões simultâneas.
    pub conexoes: usize,
    /// Duração máxima da rodada em milissegundos.
    pub duracao_ms: u64,
    /// Timeout por conexão em milissegundos.
    pub timeout_ms: u64,
}

impl PerfilCarga {
    /// Perfil de referência: 32 conexões, 2 s, timeout de 1 s.
    #[must_use]
    pub fn referencia() -> Self {
        Self {
            conexoes: 32,
            duracao_ms: 2_000,
            timeout_ms: 1_000,
        }
    }

    /// Valida os limites antes de qualquer socket.
    pub fn validar(self) -> Result<Self, String> {
        if self.conexoes == 0 || self.conexoes > 1_024 {
            return Err("conexões precisa ficar em 1..=1024".to_string());
        }
        if self.duracao_ms == 0 || self.duracao_ms > 60_000 {
            return Err("duração precisa ficar em 1..=60000 ms".to_string());
        }
        if self.timeout_ms == 0 || self.timeout_ms > 30_000 {
            return Err("timeout precisa ficar em 1..=30000 ms".to_string());
        }
        Ok(self)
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
