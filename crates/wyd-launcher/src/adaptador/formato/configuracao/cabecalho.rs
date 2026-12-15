//! Cabeçalho de `Config.bin`: `short Version` nos dois primeiros bytes.

pub(super) fn ler(bytes: &[u8]) -> i16 {
    i16::from_le_bytes([bytes[0], bytes[1]])
}

pub(super) fn escrever(saida: &mut Vec<u8>, versao: i16) {
    saida.extend_from_slice(&versao.to_le_bytes());
}
