//! Integração do decodificador `.wyt`.
//!
//! O teste que lê os arquivos reais do cliente é `#[ignore]` porque `wyd-client/files/` é
//! ignorado pelo git: rode com `cargo test --test wyt -- --ignored` numa máquina com o
//! cliente 7662 presente.

use std::fs;
use std::path::Path;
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

#[test]
#[ignore]
fn decodifica_arquivos_reais_do_cliente() {
    let base = Path::new("../../wyd-client/files/client");
    if !base.is_dir() {
        eprintln!("pulando: {base:?} ausente");
        return;
    }
    let mut contados = 0;
    for entrada in [
        "NUI/ServerList.wyt",
        "NUI/ccmode.wyt",
        "UI/PCK_Background.wyt",
    ] {
        let caminho = base.join(entrada);
        if !caminho.is_file() {
            continue;
        }
        let bytes = fs::read(&caminho).unwrap();
        let wyt = decode(&bytes).expect(entrada);
        println!(
            "{} -> {}x{} {}bpp, {} bytes de pixel",
            entrada,
            wyt.largura,
            wyt.altura,
            wyt.bpp,
            wyt.pixels.len()
        );
        assert!(wyt.largura > 0 && wyt.altura > 0);
        contados += 1;
    }
    assert!(contados > 0, "nenhum .wyt real encontrado em {base:?}");
}
