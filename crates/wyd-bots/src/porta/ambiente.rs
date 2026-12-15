//! Porta de ambiente dos bots (`B0`/`B3`).
//!
//! O ambiente reúne o alvo configurado, o relógio e a saída; cada capacidade tem
//! uma porta própria composta aqui. O domínio e a aplicação não leem
//! `std::env` nem abrem socket diretamente.

use std::net::SocketAddr;

use super::relogio::PortaDeRelogio;
use super::saida_relatorio::PortaDeSaidaRelatorio;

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

/// Porta do ambiente de execução dos cenários.
pub trait PortaDeAmbiente: PortaDeRelogio + PortaDeSaidaRelatorio {
    /// Alvo configurado para os cenários.
    fn alvo(&self) -> Alvo;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alvo_parseia_loopback() {
        assert_eq!(Alvo::parse("127.0.0.1:7100").unwrap(), Alvo::local());
        assert!(Alvo::parse("sem-porta").is_err());
    }
}
