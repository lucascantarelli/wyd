//! Codec da grade 10×11×64 do `serverlist.bin`.

use super::{ServerlistError, ADDR_LEN, BIN_SIZE, OBFUSCATION_KEY};
use crate::modelo::canal::{Entrada, CHANNEL_COUNT, GROUP_COUNT};

/// Codifica a grade 10×11×64 com ofuscação por célula.
pub fn build(entries: &[Entrada]) -> Result<Vec<u8>, ServerlistError> {
    if entries.is_empty() {
        return Err(ServerlistError::TamanhoInvalido {
            esperado: 1,
            obtido: 0,
        });
    }
    let mut bin = vec![0u8; BIN_SIZE];
    for e in entries {
        if e.grupo >= GROUP_COUNT {
            return Err(ServerlistError::GrupoForaDoIntervalo { grupo: e.grupo });
        }
        if e.canal >= CHANNEL_COUNT {
            return Err(ServerlistError::CanalForaDoIntervalo { canal: e.canal });
        }
        if e.endereco.len() >= ADDR_LEN {
            return Err(ServerlistError::EnderecoLongo {
                grupo: e.grupo,
                canal: e.canal,
            });
        }
        let slot = (e.grupo * CHANNEL_COUNT + e.canal) * ADDR_LEN;
        let bytes = e.endereco.as_bytes();
        bin[slot..slot + bytes.len()].copy_from_slice(bytes);
    }
    // ofuscação: cada byte + key[63 - i].
    for slot in (0..BIN_SIZE).step_by(ADDR_LEN) {
        for i in 0..ADDR_LEN {
            bin[slot + i] = bin[slot + i].wrapping_add(OBFUSCATION_KEY[ADDR_LEN - 1 - i]);
        }
    }
    Ok(bin)
}

/// Decodifica o `.bin` em grade `[grupo][canal] = endereço`.
pub fn decode(bin: &[u8]) -> Result<Vec<Vec<String>>, ServerlistError> {
    if bin.len() != BIN_SIZE {
        return Err(ServerlistError::TamanhoInvalido {
            esperado: BIN_SIZE,
            obtido: bin.len(),
        });
    }
    let mut grid = vec![vec![String::new(); CHANNEL_COUNT]; GROUP_COUNT];
    for (group, row) in grid.iter_mut().enumerate() {
        for (channel, cell) in row.iter_mut().enumerate() {
            let slot = (group * CHANNEL_COUNT + channel) * ADDR_LEN;
            let mut bytes = [0u8; ADDR_LEN];
            for i in 0..ADDR_LEN {
                bytes[i] = bin[slot + i].wrapping_sub(OBFUSCATION_KEY[ADDR_LEN - 1 - i]);
            }
            let end = bytes.iter().position(|&b| b == 0).unwrap_or(ADDR_LEN);
            *cell = String::from_utf8_lossy(&bytes[..end]).to_string();
        }
    }
    Ok(grid)
}
