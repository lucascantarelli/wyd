//! Posições de `Config.bin`: `short Config[14]` após o cabeçalho de 2 bytes.

use crate::modelo::configuracao::TAMANHO;

const INICIO: usize = 2;
const QUANTIDADE: usize = (TAMANHO - INICIO) / 2;

pub(super) fn ler(bytes: &[u8]) -> [i16; QUANTIDADE] {
    let mut bruto = [0i16; QUANTIDADE];
    for (indice, slot) in bruto.iter_mut().enumerate() {
        let inicio = INICIO + indice * 2;
        *slot = i16::from_le_bytes([bytes[inicio], bytes[inicio + 1]]);
    }
    bruto
}

pub(super) fn escrever(saida: &mut Vec<u8>, bruto: &[i16; QUANTIDADE]) {
    for slot in bruto {
        saida.extend_from_slice(&slot.to_le_bytes());
    }
}
