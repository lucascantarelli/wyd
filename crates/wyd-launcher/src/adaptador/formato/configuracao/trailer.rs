//! Trailer legado opcional de `Config.bin`: 2 bytes após as 14 posições.

use crate::modelo::configuracao::{TAMANHO, TAMANHO_COM_TRAILER};

pub(super) fn ler(bytes: &[u8]) -> ([u8; 2], bool) {
    let tem_trailer = bytes.len() == TAMANHO_COM_TRAILER;
    let mut trailer = [0u8; 2];
    if tem_trailer {
        trailer.copy_from_slice(&bytes[TAMANHO..TAMANHO_COM_TRAILER]);
    }
    (trailer, tem_trailer)
}

pub(super) fn escrever(saida: &mut Vec<u8>, trailer: [u8; 2], tem_trailer: bool) {
    if tem_trailer {
        saida.extend_from_slice(&trailer);
    }
}
