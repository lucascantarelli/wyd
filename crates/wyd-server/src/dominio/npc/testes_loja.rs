use super::super::basemob::EF_AMOUNT;
use super::super::encodacao::codificar_cp1252;
use super::*;

const SHA_ACESSORIOS: &str = "547e63ee928daf84126df48abb6d86cfe986ff6db6a03d1b481594e3feb749f7";

fn linha(slot: i16, item_index: i32, efeitos: [[i16; 2]; 3], quantity: i16) -> LinhaDeLoja {
    LinhaDeLoja {
        npc_id: 3696,
        slot,
        item_index,
        efeitos,
        quantity,
    }
}

fn conteudo_com_loja(merchant: i16, linhas: Vec<LinhaDeLoja>) -> ConteudoNpc {
    ConteudoNpc {
        definicoes: vec![DefinicaoNpc {
            id: 3696,
            template_name: String::from("Acessorios"),
            display_name: String::from("Acessorios"),
            enabled: true,
            mapa: 0,
            pos_x: 2095,
            pos_y: 2095,
            route_type: 0,
            merchant,
            generator_index: None,
        }],
        templates: vec![TemplateNpcSha {
            template_name: String::from("Acessorios"),
            sha256: SHA_ACESSORIOS.to_string(),
        }],
        linhas_de_loja: linhas,
    }
}

fn vazio() -> [[i16; 2]; 3] {
    [[0, 0], [0, 0], [0, 0]]
}

#[test]
fn preparo_ordena_loja_e_atender_monta_shop_list_por_merchant() {
    let linhas = vec![
        linha(20, 4131, [[43, 4], [0, 0], [0, 0]], 1),
        linha(0, 3322, vazio(), 10),
        linha(3, 591, [[43, 4], [0, 0], [0, 0]], 5),
    ];
    let prontos = preparar_do_mapa(&conteudo_com_loja(1, linhas), MAPA_ARMIA).expect("prepara");
    let loja = &prontos[0].loja;
    assert_eq!(
        loja.iter().map(|item| item.slot).collect::<Vec<_>>(),
        vec![0, 3, 20]
    );
    assert_eq!(loja[0].item_index, 3322);
    assert_eq!(loja[0].quantity, 10);
    assert_eq!(loja[2].item_index, 4131);
    assert_eq!(loja[2].efeitos, [[43, 4], [0, 0], [0, 0]]);

    let AcaoDeLoja::AbrirLista {
        shop_type,
        itens,
        saudacao,
    } = atender(1, loja).expect("atende merchant 1")
    else {
        panic!("merchant 1 deve abrir lista");
    };
    assert_eq!(shop_type, 1);
    assert_eq!(saudacao, "Bem-vindo à minha loja!");
    let mut esperado = [0u8; 8];
    esperado[..2].copy_from_slice(&3322i16.to_le_bytes());
    esperado[2..4].copy_from_slice(&[EF_AMOUNT, 10]);
    assert_eq!(itens[0], esperado, "quantity>1 vira EF_AMOUNT no par livre");
    let mut esperado_slot3 = [0u8; 8];
    esperado_slot3[..2].copy_from_slice(&591i16.to_le_bytes());
    esperado_slot3[2..4].copy_from_slice(&[43, 4]);
    esperado_slot3[4..6].copy_from_slice(&[EF_AMOUNT, 5]);
    assert_eq!(
        itens[3], esperado_slot3,
        "efeito original preservado e EF_AMOUNT no primeiro par livre"
    );
    let mut esperado_slot20 = [0u8; 8];
    esperado_slot20[..2].copy_from_slice(&4131i16.to_le_bytes());
    esperado_slot20[2..4].copy_from_slice(&[43, 4]);
    assert_eq!(itens[20], esperado_slot20);
    for (indice, item) in itens.iter().enumerate() {
        if ![0, 3, 20].contains(&indice) {
            assert_eq!(*item, [0u8; 8], "slot {indice} vazio");
        }
    }

    let AcaoDeLoja::AbrirLista { shop_type, .. } = atender(19, loja).expect("atende merchant 19")
    else {
        panic!("merchant 19 deve abrir lista");
    };
    assert_eq!(shop_type, 3);
    let AcaoDeLoja::Painel(texto) = atender(0, loja).expect("atende merchant 0") else {
        panic!("merchant 0 deve receber painel");
    };
    assert_eq!(texto, "Este NPC não é um mercante.");
    assert_eq!(
        atender(2, loja).expect("atende merchant 2"),
        AcaoDeLoja::AbrirBau
    );
    assert_eq!(
        atender(36, loja).expect("atende merchant 36"),
        AcaoDeLoja::Silenciosa
    );
}

#[test]
fn preparo_recusa_linhas_de_loja_fora_das_faixas() {
    let casos = [
        linha(27, 591, vazio(), 1),
        linha(-1, 591, vazio(), 1),
        linha(0, 0, vazio(), 1),
        linha(0, 40_000, vazio(), 1),
        linha(0, 591, vazio(), 0),
        linha(0, 591, vazio(), 256),
        linha(0, 591, [[256, 0], [0, 0], [0, 0]], 1),
        linha(0, 591, [[0, -1], [0, 0], [0, 0]], 1),
    ];
    for caso in casos {
        let erro = preparar_do_mapa(&conteudo_com_loja(1, vec![caso]), MAPA_ARMIA)
            .expect_err("linha inválida deve falhar");
        assert!(
            matches!(erro, ErroNpc::LojaInvalida { npc_id: 3696, .. }),
            "caso {caso:?}: {erro:?}"
        );
    }
    let duplicado = vec![linha(4, 591, vazio(), 1), linha(4, 633, vazio(), 1)];
    assert!(matches!(
        preparar_do_mapa(&conteudo_com_loja(1, duplicado), MAPA_ARMIA),
        Err(ErroNpc::LojaInvalida { npc_id: 3696, .. })
    ));
}

#[test]
fn dialogo_da_loja_embutido_e_cp1252_dentro_de_128_bytes() {
    let textos = [
        (
            atender(0, &[]).expect("painel"),
            "Este NPC não é um mercante.",
        ),
        (atender(1, &[]).expect("lista"), "saudacao"),
    ];
    let AcaoDeLoja::Painel(texto) = textos[0].0 else {
        panic!("painel esperado");
    };
    assert_eq!(texto, textos[0].1);
    let AcaoDeLoja::AbrirLista { saudacao, .. } = textos[1].0 else {
        panic!("lista esperada");
    };
    assert_eq!(saudacao, "Bem-vindo à minha loja!");
    for texto in [texto, saudacao] {
        let bytes = codificar_cp1252(texto).expect("CP1252");
        assert!(!bytes.is_empty());
        assert!(bytes.len() <= 128, "{} bytes", bytes.len());
    }
}
