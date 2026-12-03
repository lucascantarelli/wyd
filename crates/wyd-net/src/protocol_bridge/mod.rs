//! Ponte de protocolo (`RF-NET-002`, `RF-NET-005`).
//!
//! O layout de fio e o handshake real são do `wyd-protocol`; enquanto `LPRT-03` não tiver
//! captura, esta ponte só valida o build-alvo fixado em 7662 e recusa qualquer outro. Nenhum
//! offset ou byte de handshake é inventado aqui.

use crate::error::Erro;

/// Build do cliente fixado em `LPRT-09`.
pub const BUILD_ALVO: u16 = 7662;

/// Handshake validado: só o build, sem payload inventado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handshake {
    build: u16,
}

impl Handshake {
    /// Valida o build declarado; qualquer valor diferente de 7662 é recusado.
    pub fn novo(build: u16) -> Result<Self, Erro> {
        if build == BUILD_ALVO {
            Ok(Self { build })
        } else {
            Err(Erro::BuildIncompativel(build))
        }
    }

    /// Build aceito.
    pub fn build(&self) -> u16 {
        self.build
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_somente_o_build_alvo() {
        assert_eq!(Handshake::novo(7662).unwrap().build(), 7662);
        assert!(matches!(
            Handshake::novo(7000),
            Err(Erro::BuildIncompativel(7000))
        ));
    }
}
