//! Formato do `serverlist.bin` (7040 B) e do `sn.bin` (143 B) do cliente 7662.
//!
//! Porte fiel do gerador de referência do legado (`serverlist.mjs`) e do leiaute medido no
//! cliente 7662, fixado em `tests/fixtures/serverlist/golden-7662.bin`. Cada célula de 64 B é
//! ASCII terminado em NUL com cada byte somado de [`OBFUSCATION_KEY[63 - i]`]; decodificar é
//! subtrair a mesma tabela na ordem invertida. O modelo (`Entrada`, `CanalJogo`, `SnInfo`) e as
//! regras puras ficam em [`crate::modelo::canal`] e [`crate::dominio::lista_servidores`]; este
//! adaptador guarda o codec binário.

mod bin;
mod erro;
mod sn;

use crate::modelo::canal::{CHANNEL_COUNT, GROUP_COUNT};

pub use bin::{build, decode};
pub use erro::ServerlistError;
pub use sn::{build_sn, parse_sn};

/// Largura fixa de uma célula, em bytes.
pub const ADDR_LEN: usize = 64;
/// Tamanho exato do `serverlist.bin`.
pub const BIN_SIZE: usize = GROUP_COUNT * CHANNEL_COUNT * ADDR_LEN;

/// Tamanho exato do `sn.bin`.
pub const SN_SIZE: usize = 143;
/// Largura de um nome de slot no `sn.bin`.
pub const NAME_LEN: usize = 9;
/// Quantidade de slots no `sn.bin`.
pub const SN_SLOTS: usize = 11;
/// Offset dos contadores no `sn.bin`.
pub const COUNTER_OFFSET: usize = 99;

/// Converte uma célula terminada em NUL em texto (UTF-8 tolerante).
fn texto_celula(bytes: &[u8]) -> String {
    let fim = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..fim]).into_owned()
}

/// Tabela estática que o legado soma a cada byte (`Basedef.cpp:6927`).
pub const OBFUSCATION_KEY: [u8; ADDR_LEN] = [
    0xa4, 0xa1, 0xa4, 0xa4, 0xa4, 0xa7, 0xa4, 0xa9, 0xa4, 0xb1, 0xa4, 0xb2, 0xa4, 0xb5, 0xa4, 0xb7,
    0xa4, 0xb8, 0xa4, 0xba, 0xa4, 0xbb, 0xa4, 0xbc, 0xa4, 0xbd, 0xa4, 0xbe, 0xa4, 0xbf, 0xa4, 0xc1,
    0xa4, 0xc3, 0xa4, 0xc5, 0xa4, 0xc7, 0xa4, 0xcb, 0xa4, 0xcc, 0xa4, 0xd0, 0xa4, 0xd1, 0xa4, 0xd3,
    0xa4, 0xbf, 0xa4, 0xc4, 0xa4, 0xd3, 0xa4, 0xc7, 0xa4, 0xcc, 0xb0, 0xa1, 0xb3, 0xaa, 0xb4, 0xd9,
];

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dominio::lista_servidores::{channel_row_count, filled};
    use crate::modelo::canal::Entrada;
    use std::collections::BTreeMap;

    #[test]
    fn build_decode_roundtrip() {
        let entries = vec![
            Entrada {
                grupo: 0,
                canal: 0,
                endereco: "http://127.0.0.1/serv00.htm".into(),
            },
            Entrada {
                grupo: 0,
                canal: 1,
                endereco: "127.0.0.1".into(),
            },
            Entrada {
                grupo: 0,
                canal: 2,
                endereco: "127.0.0.2".into(),
            },
        ];
        let bin = build(&entries).unwrap();
        assert_eq!(bin.len(), BIN_SIZE);
        let grid = decode(&bin).unwrap();
        assert_eq!(grid[0][0], "http://127.0.0.1/serv00.htm");
        assert_eq!(grid[0][1], "127.0.0.1");
        assert_eq!(grid[0][2], "127.0.0.2");
        assert_eq!(
            filled(&grid),
            vec![
                "0 0 http://127.0.0.1/serv00.htm".to_string(),
                "0 1 127.0.0.1".to_string(),
                "0 2 127.0.0.2".to_string(),
            ]
        );
    }

    #[test]
    fn decode_tamanho_invalido() {
        assert!(decode(&[0u8; 10]).is_err());
    }

    #[test]
    fn build_sn_roundtrip() {
        let mut names = BTreeMap::new();
        names.insert(1, "WYD".to_string());
        let sn = build_sn(&[1], None, &names).unwrap();
        assert_eq!(sn.len(), SN_SIZE);
        let info = parse_sn(&sn).unwrap();
        assert_eq!(info.first_byte, 0xd6);
        assert_eq!(info.names[1], "WYD");
        assert_eq!(info.counters[1], 2);
        assert_eq!(channel_row_count(&info), 2);
    }

    #[test]
    fn parse_sn_tamanho_invalido() {
        assert!(parse_sn(&[0u8; 10]).is_err());
    }

    #[test]
    fn build_sn_sem_servidor_erro() {
        let names = BTreeMap::new();
        assert!(build_sn(&[1], None, &names).is_err());
    }
}
