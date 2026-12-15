//! Codec do `sn.bin` (143 B): nomes de slot e contadores.

use std::collections::BTreeMap;

use super::{ServerlistError, COUNTER_OFFSET, NAME_LEN, SN_SIZE, SN_SLOTS};
use crate::dominio::lista_servidores::channel_row_count;
use crate::modelo::canal::SnInfo;

/// Lê o `sn.bin` (143 B).
pub fn parse_sn(buf: &[u8]) -> Result<SnInfo, ServerlistError> {
    if buf.len() != SN_SIZE {
        return Err(ServerlistError::TamanhoInvalido {
            esperado: SN_SIZE,
            obtido: buf.len(),
        });
    }
    let mut names = Vec::with_capacity(SN_SLOTS);
    for slot in 0..SN_SLOTS {
        let start = slot * NAME_LEN;
        let slice = &buf[start..start + NAME_LEN];
        let end = slice.iter().position(|&b| b == 0).unwrap_or(NAME_LEN);
        names.push(String::from_utf8_lossy(&slice[..end]).to_string());
    }
    let mut counters = Vec::with_capacity(SN_SLOTS);
    for slot in 0..SN_SLOTS {
        let off = COUNTER_OFFSET + slot * 4;
        let v = i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
        counters.push(v);
    }
    Ok(SnInfo {
        first_byte: buf[0],
        names,
        counters,
    })
}

/// Gera `sn.bin`. `groups` = grupos usados; `names` = identidade (slot -> nome).
pub fn build_sn(
    groups: &[usize],
    previous: Option<&SnInfo>,
    names: &BTreeMap<usize, String>,
) -> Result<Vec<u8>, ServerlistError> {
    let mut buf = vec![0u8; SN_SIZE];
    // slot 0 cabeçalho reservado.
    buf[0] = previous.map(|p| p.first_byte).unwrap_or(0xd6);
    let reserved = b"eserved";
    buf[1..1 + reserved.len()].copy_from_slice(reserved);
    let canais = previous.map(channel_row_count).unwrap_or(2);
    let cnt0 = (canais + 1) as i32;
    write_i32_le(&mut buf, COUNTER_OFFSET, cnt0);
    for &group in groups {
        let slot = group;
        if !(1..SN_SLOTS).contains(&slot) {
            return Err(ServerlistError::SlotInvalido(slot));
        }
        let nome = names.get(&slot).ok_or(ServerlistError::SemServidor(slot))?;
        if nome.len() > NAME_LEN - 1 {
            return Err(ServerlistError::NomeLongo { slot });
        }
        let off = slot * NAME_LEN;
        let b = nome.as_bytes();
        buf[off..off + b.len()].copy_from_slice(b);
        write_i32_le(&mut buf, COUNTER_OFFSET + slot * 4, (group + 1) as i32);
    }
    Ok(buf)
}

fn write_i32_le(buf: &mut [u8], off: usize, v: i32) {
    let b = v.to_le_bytes();
    buf[off..off + 4].copy_from_slice(&b);
}
