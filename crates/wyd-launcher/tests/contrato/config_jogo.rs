//! Vetor fixo de `Config.bin`: o cliente lê 30 bytes (versão + 14 posições `i16`).

use wyd_launcher::config_jogo::{ConfigError, ConfigJogo, TAMANHO};

/// Snapshot medido do `Config.bin` do cliente 7662: versão 7649 e
/// `Config = [7, 2, 20, 20, -1, 49, 2, 1, 1, 1, 0, 0, 0, 1]`.
const VETOR: [u8; TAMANHO] = [
    0xe1, 0x1d, 0x07, 0x00, 0x02, 0x00, 0x14, 0x00, 0x14, 0x00, 0xff, 0xff, 0x31, 0x00, 0x02, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
];

#[test]
fn vetor_de_30_bytes_e_lido_e_regravado() {
    let cfg = ConfigJogo::parse(&VETOR).expect("vetor válido");
    assert_eq!(cfg.versao(), 7649);
    assert_eq!(
        cfg.valores(),
        [7, 2, 20, 20, -1, 49, 2, 1, 1, 1, 0, 0, 0, 1]
    );
    assert_eq!(cfg.modo_video_index(), 7);
    assert_eq!(cfg.resolucao(), (800, 600, 32));
    assert_eq!((cfg.som(), cfg.musica(), cfg.brilho()), (20, 20, 49));
    assert!(cfg.janela());
    assert_eq!(cfg.to_bytes(), VETOR.to_vec());
}

#[test]
fn trailer_legado_de_dois_bytes_e_preservado() {
    let mut com_trailer = VETOR.to_vec();
    com_trailer.extend_from_slice(&[0xaa, 0xbb]);
    let cfg = ConfigJogo::parse(&com_trailer).expect("com trailer");
    assert_eq!(cfg.to_bytes(), com_trailer);
}

#[test]
fn tamanhos_fora_de_30_ou_32_sao_recusados() {
    for caso in [&VETOR[..29], &VETOR[..0], &[0u8; 31], &[0u8; 33]] {
        assert!(
            matches!(ConfigJogo::parse(caso), Err(ConfigError::Tamanho(n)) if n == caso.len()),
            "aceitou {} bytes",
            caso.len()
        );
    }
}

#[test]
fn setters_recusam_fora_da_faixa_sem_alterar_o_vetor() {
    let mut cfg = ConfigJogo::parse(&VETOR).expect("vetor válido");
    let antes = cfg.valores();
    for (resultado, campo) in [
        (cfg.definir_modo_video(0), "modo de vídeo"),
        (cfg.definir_suavizacao(3), "suavização"),
        (cfg.definir_som(101), "som"),
        (cfg.definir_musica(101), "música"),
        (cfg.definir_brilho(101), "brilho"),
        (cfg.definir_cursor(3), "cursor"),
    ] {
        assert!(
            matches!(resultado, Err(ConfigError::Valor { campo: nome, .. }) if nome == campo),
            "esperava recusa de `{campo}`"
        );
    }
    assert_eq!(cfg.valores(), antes);
    assert_eq!(cfg.to_bytes(), VETOR.to_vec());
}
