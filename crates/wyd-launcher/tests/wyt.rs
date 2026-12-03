//! Integração do decodificador `.wyt` com fixtures sintéticas byte-exatas.
//!
//! A paridade com os `.wyt` reais do cliente 7662 (árvore ignorada pelo git) é a ferramenta
//! `cargo run --example paridade_cliente`, não um teste `#[ignore]`.

use wyd_launcher::wyt::{decode, WytError, MAGIC, PIXEL_OFFSET, TRAILER_LEN};

fn synth(largura: u16, altura: u16, bpp: u8) -> Vec<u8> {
    let por_pixel = bpp as usize / 8;
    let mut v =
        vec![0u8; PIXEL_OFFSET + largura as usize * altura as usize * por_pixel + TRAILER_LEN];
    v[0..4].copy_from_slice(&MAGIC);
    v[0x10..0x12].copy_from_slice(&largura.to_le_bytes());
    v[0x12..0x14].copy_from_slice(&altura.to_le_bytes());
    v[0x14] = bpp;
    v
}

#[test]
fn sintetico_32bpp_redondo() {
    let wyt = decode(&synth(4, 3, 32)).unwrap();
    assert_eq!((wyt.largura, wyt.altura, wyt.bpp), (4, 3, 32));
    assert_eq!(wyt.pixels.len(), 4 * 3 * 4);
}

#[test]
fn recusa_bpp_8_e_16() {
    for bpp in [8u8, 16u8] {
        assert_eq!(
            decode(&synth(1, 1, bpp)),
            Err(WytError::BppNaoSuportado(bpp))
        );
    }
}

#[test]
fn recusa_curto() {
    assert!(matches!(decode(&[0u8; 4]), Err(WytError::Curto { .. })));
}
