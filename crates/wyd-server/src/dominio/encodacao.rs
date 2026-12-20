//! Codificação de nomes no fio: `CP1252` fixo com terminador `NUL` (`LPRT-06`).
//!
//! O codec do `wyd-protocol` continua byte cru e não transcodifica. O servidor
//! converte o texto Unicode do banco para a tabela do cliente 7662 antes de
//! preencher qualquer `char[N]`; caractere fora da tabela é recusado.

use std::fmt;

/// Falha ao codificar texto para CP1252.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroCp1252 {
    /// O texto contém um caractere que não existe na tabela CP1252.
    ForaDaTabela(char),
    /// O texto contém `NUL`, que encerraria o campo antes do fim.
    Nulo,
    /// Os bytes codificados não cabem no campo de destino.
    Longo {
        /// Capacidade do campo.
        max: usize,
        /// Bytes necessários.
        got: usize,
    },
    /// Byte sem glifo definido na tabela CP1252.
    ByteInvalido(u8),
}

impl fmt::Display for ErroCp1252 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ForaDaTabela(ch) => write!(f, "caractere fora do CP1252: {ch:?}"),
            Self::Nulo => write!(f, "nome contém NUL"),
            Self::Longo { max, got } => {
                write!(f, "nome de {got} bytes não cabe no campo de {max}")
            }
            Self::ByteInvalido(byte) => {
                write!(f, "byte sem glifo no CP1252: {byte:#04x}")
            }
        }
    }
}

impl std::error::Error for ErroCp1252 {}

/// Converte um texto para bytes CP1252, sem terminador.
///
/// # Errors
///
/// Devolve [`ErroCp1252::ForaDaTabela`] quando algum caractere não tem byte na
/// tabela CP1252.
pub fn codificar_cp1252(texto: &str) -> Result<Vec<u8>, ErroCp1252> {
    let mut out = Vec::with_capacity(texto.len());
    for ch in texto.chars() {
        let byte = match ch {
            '\0' => return Err(ErroCp1252::Nulo),
            '\u{0000}'..='\u{007F}' | '\u{00A0}'..='\u{00FF}' => {
                u8::try_from(u32::from(ch)).map_err(|_| ErroCp1252::ForaDaTabela(ch))?
            }
            '\u{20AC}' => 0x80,
            '\u{201A}' => 0x82,
            '\u{0192}' => 0x83,
            '\u{201E}' => 0x84,
            '\u{2026}' => 0x85,
            '\u{2020}' => 0x86,
            '\u{2021}' => 0x87,
            '\u{02C6}' => 0x88,
            '\u{2030}' => 0x89,
            '\u{0160}' => 0x8A,
            '\u{2039}' => 0x8B,
            '\u{0152}' => 0x8C,
            '\u{017D}' => 0x8E,
            '\u{2018}' => 0x91,
            '\u{2019}' => 0x92,
            '\u{201C}' => 0x93,
            '\u{201D}' => 0x94,
            '\u{2022}' => 0x95,
            '\u{2013}' => 0x96,
            '\u{2014}' => 0x97,
            '\u{02DC}' => 0x98,
            '\u{2122}' => 0x99,
            '\u{0161}' => 0x9A,
            '\u{203A}' => 0x9B,
            '\u{0153}' => 0x9C,
            '\u{017E}' => 0x9E,
            '\u{0178}' => 0x9F,
            other => return Err(ErroCp1252::ForaDaTabela(other)),
        };
        out.push(byte);
    }
    Ok(out)
}

/// Converte bytes CP1252 para texto Unicode, sem terminador.
///
/// # Errors
///
/// Devolve [`ErroCp1252::ByteInvalido`] para os bytes sem glifo definido na
/// tabela (`0x81`, `0x8D`, `0x8F`, `0x90` e `0x9D`).
pub fn decodificar_cp1252(bytes: &[u8]) -> Result<String, ErroCp1252> {
    let mut out = String::with_capacity(bytes.len());
    for &byte in bytes {
        let ch = match byte {
            0x00..=0x7F | 0xA0..=0xFF => char::from(byte),
            0x80 => '\u{20AC}',
            0x82 => '\u{201A}',
            0x83 => '\u{0192}',
            0x84 => '\u{201E}',
            0x85 => '\u{2026}',
            0x86 => '\u{2020}',
            0x87 => '\u{2021}',
            0x88 => '\u{02C6}',
            0x89 => '\u{2030}',
            0x8A => '\u{0160}',
            0x8B => '\u{2039}',
            0x8C => '\u{0152}',
            0x8E => '\u{017D}',
            0x91 => '\u{2018}',
            0x92 => '\u{2019}',
            0x93 => '\u{201C}',
            0x94 => '\u{201D}',
            0x95 => '\u{2022}',
            0x96 => '\u{2013}',
            0x97 => '\u{2014}',
            0x98 => '\u{02DC}',
            0x99 => '\u{2122}',
            0x9A => '\u{0161}',
            0x9B => '\u{203A}',
            0x9C => '\u{0153}',
            0x9E => '\u{017E}',
            0x9F => '\u{0178}',
            outro => return Err(ErroCp1252::ByteInvalido(outro)),
        };
        out.push(ch);
    }
    Ok(out)
}

/// Codifica o nome em CP1252 e preenche o campo fixo com padding `NUL`.
///
/// # Errors
///
/// Devolve [`ErroCp1252`] quando o texto não cabe no campo ou tem caractere
/// fora da tabela; o destino fica intacto em erro.
pub fn preencher_nome(destino: &mut [u8], texto: &str) -> Result<(), ErroCp1252> {
    let bytes = codificar_cp1252(texto)?;
    if bytes.len() > destino.len() {
        return Err(ErroCp1252::Longo {
            max: destino.len(),
            got: bytes.len(),
        });
    }
    destino.fill(0);
    destino[..bytes.len()].copy_from_slice(&bytes);
    Ok(())
}

/// Como [`preencher_nome`], mas trunca no limite do campo (usado no nome da
/// conta, que o cliente antigo já limitava a 16 bytes).
pub fn preencher_nome_truncado(destino: &mut [u8], texto: &str) -> Result<(), ErroCp1252> {
    let bytes = codificar_cp1252(texto)?;
    let total = bytes.len().min(destino.len());
    destino.fill(0);
    destino[..total].copy_from_slice(&bytes[..total]);
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acentos_portugueses_saem_em_cp1252_com_nul() {
        let mut nome = [0xAAu8; 16];
        preencher_nome(&mut nome, "Caçadora").expect("cabe e é CP1252");
        assert_eq!(&nome[..8], b"Ca\xe7adora");
        assert_eq!(&nome[8..], &[0u8; 8]);
        assert_eq!(
            codificar_cp1252("Guardião").expect("til"),
            b"Guardi\xe3o".to_vec()
        );
    }

    #[test]
    fn caractere_fora_da_tabela_e_recusado_sem_tocar_o_destino() {
        let mut nome = [0xAAu8; 16];
        let erro = preencher_nome(&mut nome, "名前").expect_err("fora do CP1252");
        assert!(matches!(erro, ErroCp1252::ForaDaTabela('名')));
        assert_eq!(nome, [0xAAu8; 16]);
        assert_eq!(
            preencher_nome(&mut nome, "Ca\0çadora"),
            Err(ErroCp1252::Nulo)
        );
    }

    #[test]
    fn decodifica_cp1252_e_recusa_byte_sem_glifo() {
        assert_eq!(
            decodificar_cp1252(b"Ca\xe7adora").expect("CP1252"),
            "Caçadora"
        );
        assert_eq!(
            decodificar_cp1252(&[0x80, 0x93, 0x94]).expect("sinais CP1252"),
            "€“”"
        );
        assert_eq!(
            decodificar_cp1252(&[0x81]),
            Err(ErroCp1252::ByteInvalido(0x81))
        );
    }

    #[test]
    fn nome_longo_demais_nao_copia_parcial() {
        let mut nome = [0xAAu8; 4];
        assert_eq!(
            preencher_nome(&mut nome, "Caçadora"),
            Err(ErroCp1252::Longo { max: 4, got: 8 })
        );
        assert_eq!(nome, [0xAAu8; 4]);
    }
}
