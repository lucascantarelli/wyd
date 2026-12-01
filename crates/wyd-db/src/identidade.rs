//! `GameLogin`, `GamePassword` e `NumericPin` — tipos de identidade do cliente 7662.
//!
//! Página dona: `planejamento-1.0.0/wyd-db/docs/roadmap/WYDDB-004.md` (aceita em 2026-12-01).
//! Referência: `wyd-docs/docs/sistemas/wyd-db/guia-desenvolvedor/modelos-e-invariantes.md` §1 e §3.

use std::fmt;

/// Erro de construção de um tipo de identidade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentidadeError {
    /// O número de bytes não coincide com a forma publicada.
    TamanhoInvalido {
        /// Nome do tipo.
        tipo: &'static str,
        /// Tamanho esperado em bytes.
        esperado: usize,
        /// Tamanho recebido em bytes.
        obtido: usize,
    },
}

impl fmt::Display for IdentidadeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TamanhoInvalido {
                tipo,
                esperado,
                obtido,
            } => write!(f, "{tipo}: esperado {esperado} bytes, recebido {obtido}"),
        }
    }
}

impl std::error::Error for IdentidadeError {}

/// Login do cliente 7662: exatamente 16 bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct GameLogin([u8; 16]);

impl GameLogin {
    /// Os bytes do login.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl TryFrom<&[u8]> for GameLogin {
    type Error = IdentidadeError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        if bytes.len() != 16 {
            return Err(IdentidadeError::TamanhoInvalido {
                tipo: "GameLogin",
                esperado: 16,
                obtido: bytes.len(),
            });
        }
        let mut arr = [0u8; 16];
        arr.copy_from_slice(bytes);
        Ok(Self(arr))
    }
}

impl fmt::Debug for GameLogin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GameLogin(<redacted>)")
    }
}

/// Senha do jogo no formato do cliente: exatamente 12 bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct GamePassword([u8; 12]);

impl GamePassword {
    /// Os bytes da senha.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 12] {
        &self.0
    }
}

impl TryFrom<&[u8]> for GamePassword {
    type Error = IdentidadeError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        if bytes.len() != 12 {
            return Err(IdentidadeError::TamanhoInvalido {
                tipo: "GamePassword",
                esperado: 12,
                obtido: bytes.len(),
            });
        }
        let mut arr = [0u8; 12];
        arr.copy_from_slice(bytes);
        Ok(Self(arr))
    }
}

impl fmt::Debug for GamePassword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GamePassword(<redacted>)")
    }
}

/// PIN numérico de 6 posições: exatamente 6 bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct NumericPin([u8; 6]);

impl NumericPin {
    /// Os bytes do PIN.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 6] {
        &self.0
    }
}

impl TryFrom<&[u8]> for NumericPin {
    type Error = IdentidadeError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        if bytes.len() != 6 {
            return Err(IdentidadeError::TamanhoInvalido {
                tipo: "NumericPin",
                esperado: 6,
                obtido: bytes.len(),
            });
        }
        let mut arr = [0u8; 6];
        arr.copy_from_slice(bytes);
        Ok(Self(arr))
    }
}

impl fmt::Debug for NumericPin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NumericPin(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_login_aceita_16_bytes() {
        let bytes = [1u8; 16];
        let login = GameLogin::try_from(&bytes[..]).expect("16 bytes");
        assert_eq!(login.as_bytes(), &bytes);
    }

    #[test]
    fn game_login_recusa_15_e_17_bytes() {
        assert!(GameLogin::try_from(&[0u8; 15][..]).is_err());
        assert!(GameLogin::try_from(&[0u8; 17][..]).is_err());
    }

    #[test]
    fn game_login_debug_nao_imprime_valor() {
        let bytes = [0xAB; 16];
        let login = GameLogin::try_from(&bytes[..]).expect("16 bytes");
        let debug = format!("{login:?}");
        assert!(debug.contains("<redacted>"));
        assert!(!debug.contains("ab") && !debug.contains("AB") && !debug.contains("171"));
    }

    #[test]
    fn game_password_aceita_12_bytes() {
        let bytes = [2u8; 12];
        let senha = GamePassword::try_from(&bytes[..]).expect("12 bytes");
        assert_eq!(senha.as_bytes(), &bytes);
    }

    #[test]
    fn game_password_recusa_11_e_13_bytes() {
        assert!(GamePassword::try_from(&[0u8; 11][..]).is_err());
        assert!(GamePassword::try_from(&[0u8; 13][..]).is_err());
    }

    #[test]
    fn game_password_debug_nao_imprime_valor() {
        let bytes = [0xCD; 12];
        let senha = GamePassword::try_from(&bytes[..]).expect("12 bytes");
        let debug = format!("{senha:?}");
        assert!(debug.contains("<redacted>"));
    }

    #[test]
    fn numeric_pin_aceita_6_bytes() {
        let bytes = [3u8; 6];
        let pin = NumericPin::try_from(&bytes[..]).expect("6 bytes");
        assert_eq!(pin.as_bytes(), &bytes);
    }

    #[test]
    fn numeric_pin_recusa_5_e_7_bytes() {
        assert!(NumericPin::try_from(&[0u8; 5][..]).is_err());
        assert!(NumericPin::try_from(&[0u8; 7][..]).is_err());
    }

    #[test]
    fn numeric_pin_debug_nao_imprime_valor() {
        let bytes = [0xEF; 6];
        let pin = NumericPin::try_from(&bytes[..]).expect("6 bytes");
        let debug = format!("{pin:?}");
        assert!(debug.contains("<redacted>"));
    }

    #[test]
    fn erro_tamanho_invalido_nao_contem_valor() {
        let err = GameLogin::try_from(&[0u8; 15][..]).unwrap_err();
        let msg = format!("{err}");
        assert!(!msg.contains("0") || msg.contains("esperado 16"));
    }
}
