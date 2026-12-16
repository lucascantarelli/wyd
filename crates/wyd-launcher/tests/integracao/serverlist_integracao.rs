//! Integração do formato `serverlist.bin`/`sn.bin` no `wyd-launcher`.

use std::collections::BTreeMap;
use wyd_launcher::serverlist::{
    build, build_sn, canais_do_grid, channel_row_count, decode, filled, parse_sn, validar_canal,
    Entrada, ListaError, ServerlistError, BIN_SIZE, SN_SIZE,
};

#[test]
fn roundtrip_build_decode() {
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
            grupo: 2,
            canal: 0,
            endereco: "10.0.0.5".into(),
        },
    ];
    let bin = build(&entries).unwrap();
    assert_eq!(bin.len(), BIN_SIZE);
    let grid = decode(&bin).unwrap();
    assert_eq!(grid[0][0], "http://127.0.0.1/serv00.htm");
    assert_eq!(grid[0][1], "127.0.0.1");
    assert_eq!(grid[2][0], "10.0.0.5");
    assert_eq!(filled(&grid).len(), 3);
}

#[test]
fn sn_roundtrip_com_identidade() {
    let mut names = BTreeMap::new();
    names.insert(1, "WYD".to_string());
    names.insert(2, "WYD2".to_string());
    let sn = build_sn(&[1, 2], None, &names).unwrap();
    assert_eq!(sn.len(), SN_SIZE);
    let info = parse_sn(&sn).unwrap();
    assert_eq!(info.names[1], "WYD");
    assert_eq!(info.names[2], "WYD2");
    assert_eq!(info.counters[1], 2);
    assert_eq!(info.counters[2], 3);
    assert_eq!(channel_row_count(&info), 2);

    let mut um_so = BTreeMap::new();
    um_so.insert(1, "WYD".to_string());
    let mut anterior = info.clone();
    anterior.first_byte = 0x42;
    anterior.counters[0] = 4;
    let reescrito = build_sn(&[1], Some(&anterior), &um_so).unwrap();
    let segundo = parse_sn(&reescrito).unwrap();
    assert_eq!(segundo.first_byte, 0x42);
    assert_eq!(segundo.counters[0], 4);
    assert_eq!(segundo.names[1], "WYD");
    assert_eq!(segundo.names[2], "");
}

#[test]
fn decode_rejeita_tamanho_errado() {
    assert!(matches!(
        decode(&[0u8; 10]),
        Err(ServerlistError::TamanhoInvalido {
            esperado: BIN_SIZE,
            obtido: 10
        })
    ));
    assert!(matches!(
        parse_sn(&[0u8; 10]),
        Err(ServerlistError::TamanhoInvalido {
            esperado: SN_SIZE,
            obtido: 10
        })
    ));
}

#[test]
fn build_rejeita_endereco_longo() {
    let entries = vec![Entrada {
        grupo: 0,
        canal: 0,
        endereco: "a".repeat(64),
    }];
    assert!(matches!(
        build(&entries),
        Err(ServerlistError::EnderecoLongo { grupo: 0, canal: 0 })
    ));
    let limite = vec![Entrada {
        grupo: 0,
        canal: 0,
        endereco: "a".repeat(63),
    }];
    let grid = decode(&build(&limite).expect("63 bytes cabem")).expect("decodifica");
    assert_eq!(grid[0][0], "a".repeat(63));
    assert!(matches!(
        build(&[]),
        Err(ServerlistError::TamanhoInvalido {
            esperado: 1,
            obtido: 0
        })
    ));
}

#[test]
fn build_recusa_grupo_ou_canal_fora_da_grade() {
    let grupo = vec![Entrada {
        grupo: 10,
        canal: 0,
        endereco: "127.0.0.1".into(),
    }];
    assert!(matches!(
        build(&grupo),
        Err(ServerlistError::GrupoForaDoIntervalo { grupo: 10 })
    ));
    let canal = vec![Entrada {
        grupo: 0,
        canal: 11,
        endereco: "127.0.0.1".into(),
    }];
    assert!(matches!(
        build(&canal),
        Err(ServerlistError::CanalForaDoIntervalo { canal: 11 })
    ));
}

#[test]
fn build_sn_recusa_slot_invalido_e_nome_longo() {
    let mut names = BTreeMap::new();
    names.insert(1, "WYD".to_string());
    assert!(matches!(
        build_sn(&[0], None, &names),
        Err(ServerlistError::SlotInvalido(0))
    ));
    assert!(matches!(
        build_sn(&[11], None, &names),
        Err(ServerlistError::SlotInvalido(11))
    ));
    names.insert(1, "123456789".to_string());
    assert!(matches!(
        build_sn(&[1], None, &names),
        Err(ServerlistError::NomeLongo { slot: 1 })
    ));
    names.insert(1, "12345678".to_string());
    assert!(build_sn(&[1], None, &names).is_ok(), "8 bytes cabem");
}

#[test]
fn lista_vazia_mostra_estado_vazio() {
    let grid = vec![vec![String::new(); 11]; 10];
    assert!(canais_do_grid(&grid).is_empty());
}

#[test]
fn celula_de_status_nao_entra_como_canal() {
    let mut grid = vec![vec![String::new(); 11]; 10];
    grid[0][0] = "http://127.0.0.1/serv00.htm".to_string();
    grid[0][1] = "127.0.0.1".to_string();
    let canais = canais_do_grid(&grid);
    assert_eq!(canais.len(), 1);
    assert_eq!((canais[0].grupo, canais[0].canal), (0, 1));
}

#[test]
fn canal_invalido_e_recusado() {
    assert!(matches!(
        validar_canal(0, 0),
        Err(ListaError::CelulaDeStatus { .. })
    ));
    assert!(matches!(
        validar_canal(0, 11),
        Err(ListaError::CanalForaDoIntervalo { .. })
    ));
    assert!(matches!(
        validar_canal(10, 1),
        Err(ListaError::GrupoForaDoIntervalo { .. })
    ));
    assert!(validar_canal(0, 1).is_ok());
}
