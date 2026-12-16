use super::*;

/// Snapshot do `Config.bin` do cliente 7662 medido em 2026-12-04 (`V`). O arquivo no disco de
/// trabalho hoje tem `Config[2] = Config[3] = 0` (regravado depois da medição); o snapshot é
/// a referência do formato, não o estado atual da pasta.
pub(crate) const REAL: [u8; 30] = [
    0xe1, 0x1d, 0x07, 0x00, 0x02, 0x00, 0x14, 0x00, 0x14, 0x00, 0xff, 0xff, 0x31, 0x00, 0x02, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
];

#[test]
fn le_o_arquivo_real_do_cliente_7662() {
    let cfg = ConfigJogo::parse(&REAL).expect("config real");
    assert_eq!(cfg.versao(), 7649);
    assert_eq!(cfg.modo_video_index(), 7);
    assert_eq!(cfg.resolucao(), (800, 600, 32));
    assert_eq!(cfg.som(), 20);
    assert_eq!(cfg.musica(), 20);
    assert_eq!(cfg.brilho(), 49);
    assert!(cfg.janela(), "Config[8] = 1 é janela");
    assert_eq!(cfg.valores()[4], -1, "posição reservada preservada");
}

#[test]
fn ida_e_volta_preserva_todos_os_bytes() {
    let cfg = ConfigJogo::parse(&REAL).expect("config real");
    assert_eq!(cfg.to_bytes(), REAL.to_vec());
}

#[test]
fn trailer_legado_de_dois_bytes_e_preservado() {
    let mut com_trailer = REAL.to_vec();
    com_trailer.extend_from_slice(&[0xaa, 0xbb]);
    let cfg = ConfigJogo::parse(&com_trailer).expect("com trailer");
    assert_eq!(cfg.to_bytes(), com_trailer);
}

#[test]
fn tamanho_errado_recusa_com_o_numero() {
    match ConfigJogo::parse(&REAL[..29]) {
        Err(ConfigError::Tamanho(29)) => {}
        outro => panic!("esperava recusa de tamanho, veio {outro:?}"),
    }
}

#[test]
fn modo_de_video_fora_da_tabela_recusa() {
    let mut valores = PADRAO;
    valores[0] = 12;
    assert!(matches!(
        ConfigJogo::com_valores(valores),
        Err(ConfigError::ModoInvalido(12))
    ));
}

#[test]
fn campo_fora_da_faixa_recusa_sem_gravar() {
    let mut cfg = ConfigJogo::padrao();
    assert!(matches!(
        cfg.definir_som(101),
        Err(ConfigError::Valor {
            campo: "som",
            valor: 101
        })
    ));
    assert_eq!(
        cfg.som(),
        100,
        "valor recusado não muda o padrão do cliente"
    );
}

#[test]
fn cursor_e_camera_giratoria_gravam_na_posicao_do_cliente() {
    let mut cfg = ConfigJogo::padrao();
    cfg.definir_cursor(1).expect("cursor do sistema");
    cfg.definir_camera_giratoria(true).expect("câmera");
    assert_eq!(cfg.cursor(), 1);
    assert!(cfg.camera_giratoria());
    assert_eq!(cfg.valores()[6], 1, "posição 6 do Config.bin");
    assert_eq!(cfg.valores()[10], 1, "posição 10 do Config.bin");

    cfg.definir_cursor(2).expect("cursor do jogo");
    cfg.definir_camera_giratoria(false).expect("sem câmera");
    assert_eq!((cfg.cursor(), cfg.camera_giratoria()), (2, false));
    assert_eq!((cfg.valores()[6], cfg.valores()[10]), (2, 0));

    // Fora de 1..=2 o cliente não distingue: o setter recusa em vez de gravar.
    assert!(cfg.definir_cursor(0).is_err());
    assert!(cfg.definir_cursor(3).is_err());
}

#[test]
fn define_resolucao_som_musica_brilho_e_efeitos() {
    let mut cfg = ConfigJogo::padrao();
    cfg.definir_modo_video(3).expect("modo");
    cfg.definir_som(80).expect("som");
    cfg.definir_musica(40).expect("música");
    cfg.definir_brilho(65).expect("brilho");
    cfg.definir_suavizacao(2).expect("suavização");
    cfg.definir_janela(false).expect("tela cheia");
    cfg.definir_dxt(true).expect("dxt");

    assert_eq!(cfg.resolucao(), (1024, 768, 16));
    assert_eq!((cfg.som(), cfg.musica(), cfg.brilho()), (80, 40, 65));
    assert_eq!(cfg.suavizacao(), 2);
    assert!(!cfg.janela());
    assert!(cfg.dxt());
    assert_eq!(
        cfg.valores()[11],
        0,
        "DXT ligado grava 0, como o cliente lê"
    );

    let redeserializado = ConfigJogo::parse(&cfg.to_bytes()).expect("roundtrip");
    assert_eq!(redeserializado, cfg);
}

#[test]
fn valores_que_o_cliente_recortaria_recusam() {
    let mut cfg = ConfigJogo::padrao();
    for (resultado, campo) in [
        (cfg.definir_modo_video(0), "modo de vídeo"),
        (cfg.definir_suavizacao(3), "suavização"),
        (cfg.definir_musica(200), "música"),
        (cfg.definir_brilho(255), "brilho"),
    ] {
        match resultado {
            Err(ConfigError::Valor { campo: nome, .. }) => assert_eq!(nome, campo),
            outro => panic!("esperava recusa de `{campo}`, veio {outro:?}"),
        }
    }

    let mut brutos = PADRAO;
    brutos[2] = 101;
    assert!(matches!(
        ConfigJogo::com_valores(brutos),
        Err(ConfigError::Valor {
            campo: "som",
            valor: 101
        })
    ));
    let mut brutos = PADRAO;
    brutos[13] = 3;
    assert!(matches!(
        ConfigJogo::com_valores(brutos),
        Err(ConfigError::Valor {
            campo: "câmera",
            valor: 3
        })
    ));
}

#[test]
fn modos_batem_com_a_tabela_do_cliente() {
    // `(largura, altura, bpp)` na ordem de `Config[0]`, lida da inicialização em
    // `0x54a062`–`0x54a1a2` (`V`, 2026-12-05).
    let esperado = [
        (640, 480, 16),
        (1600, 900, 255),
        (1024, 768, 16),
        (1280, 1024, 16),
        (1600, 1200, 16),
        (640, 480, 32),
        (800, 600, 32),
        (1024, 768, 32),
        (1280, 1024, 32),
        (1600, 1200, 32),
        (3200, 2400, 32),
    ];
    assert_eq!(MODOS.len(), esperado.len());
    for (posicao, (largura, altura, bits)) in esperado.iter().enumerate() {
        let modo = MODOS[posicao];
        assert_eq!(modo.indice as usize, posicao + 1);
        assert_eq!(
            (modo.largura, modo.altura, modo.bits),
            (*largura, *altura, *bits),
            "modo {}",
            posicao + 1
        );
        assert!(modo.descricao().contains('×'));
    }
    // O índice 2 declara 255 bits, que não existe em `DEVMODE`: a descrição avisa.
    assert!(MODOS[1].descricao().contains("padrão do desktop"));
    assert!(MODOS[0].descricao().contains("16 bits"));

    let mut cfg = ConfigJogo::padrao();
    cfg.definir_modo_video(11).expect("modo 11");
    assert_eq!(cfg.resolucao(), (3200, 2400, 32));
}

#[test]
fn defaults_batem_com_o_bloco_do_cliente_sem_arquivo() {
    // `WYD.exe` em `0x54a22b`–`0x54a2b2`: versão 7000 (o launcher grava 7649, a do cliente
    // instalado) e `Config = [7,2,100,100,-1,57,2,1,1,1,0,0,0,1]`.
    assert_eq!(PADRAO, [7, 2, 100, 100, -1, 57, 2, 1, 1, 1, 0, 0, 0, 1]);
    let padrao = ConfigJogo::padrao();
    assert_eq!(padrao.valores(), PADRAO);
    assert_eq!(padrao.versao(), VERSAO_PADRAO);
    assert_eq!((padrao.som(), padrao.musica()), (100, 100));
    assert!(padrao.janela(), "Config[8] = 1 é janela");
}

#[test]
fn tela_cheia_e_o_zero_do_config8() {
    // `Config[8] == 0` → flag 1 → `WS_POPUP` (`0x54a3dd`/`0x54a7a9`); `!= 0` →
    // `0x00CA0000` (`0x54a7b5`). Zero é tela cheia, não janela.
    let mut cfg = ConfigJogo::padrao();
    assert!(cfg.janela());
    cfg.definir_janela(false).expect("tela cheia");
    assert_eq!(cfg.valores()[8], 0);
    assert!(!cfg.janela());
    cfg.definir_janela(true).expect("janela");
    assert_eq!(cfg.valores()[8], 1);
    assert!(cfg.janela());
}
