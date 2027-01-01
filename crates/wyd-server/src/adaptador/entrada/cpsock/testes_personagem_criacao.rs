use std::io::Write;
use std::sync::Arc;

use wyd_core::modelo::id::AccountId;
use wyd_protocol::payload::{
    CNFDeleteCharacter, CNFNewCharacter, CreateCharacter, DeleteCharacter, WirePayload,
};
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, frame_character_login, ler_resposta};
use super::testes_personagem::{campo_nome, frame, resumo_de, servidor, RepoPersonagem};
use crate::dominio::personagem::NovoPersonagem;

#[test]
fn create_character_do_fio_persiste_e_responde_cnf_new_character() {
    let repo = Arc::new(RepoPersonagem::default());
    let bind = servidor(Arc::clone(&repo));
    let (mut stream, _) = abrir_login(&bind);
    let criar = CreateCharacter {
        slot: 2,
        mob_name: campo_nome("AutoTeste"),
        mob_class: 3,
    };
    stream.write_all(&frame(&criar)).expect("CreateCharacter");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFNewCharacter.wire());
    assert_eq!(pacote.len(), CNFNewCharacter::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), 30001);
    let cnf = CNFNewCharacter::decode_checked(&pacote).expect("CNFNewCharacter");
    assert_eq!(&cnf.sel.name[2][..9], b"AutoTeste");
    assert_eq!(cnf.sel.score[2].level, 0, "nível 1 no banco sai 0 no fio");
    assert_eq!(
        (
            cnf.sel.score[2].max_hp,
            cnf.sel.score[2].max_mp,
            cnf.sel.score[2].hp,
            cnf.sel.score[2].mp
        ),
        (154, 122, 77, 61),
        "77/61 base dobrado por BASE_GetCurrentScore"
    );
    assert_eq!(cnf.sel.equip[2][0].index, 31);
    assert_eq!(repo.nomes(), vec![String::from("AutoTeste")]);

    stream
        .write_all(&frame(&criar))
        .expect("CreateCharacter duplicado");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::NewCharacterFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);

    stream
        .write_all(&frame_character_login(2, 0))
        .expect("CharacterLogin");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let selecao = wyd_protocol::payload::CNFCharacterLogin::decode_checked(&pacote).expect("login");
    assert_eq!(&selecao.mob.mob_name[..9], b"AutoTeste");
    assert_eq!(selecao.mob.mob_name[12], 75, "PK neutro");
    assert_eq!(selecao.mob.current_score.level, 0);
}

#[test]
fn create_character_das_quatro_classes_responde_ficha_inicial_completa() {
    let casos = [
        (
            0_i32,
            1_i16,
            83_i32,
            46_i32,
            [8_i16, 4, 7, 6],
            [1103_i16, 1115, 1127, 1139, 1151, 861],
            0_u8,
        ),
        (
            1_i32,
            11_i16,
            61_i32,
            68_i32,
            [5_i16, 8, 5, 5],
            [1251_i16, 1265, 1277, 1289, 1301, 816],
            16_u8,
        ),
        (
            2_i32,
            21_i16,
            71_i32,
            57_i32,
            [6_i16, 6, 9, 5],
            [1403_i16, 1406, 1409, 1412, 1415, 861],
            16_u8,
        ),
        (
            3_i32,
            31_i16,
            77_i32,
            61_i32,
            [8_i16, 9, 13, 6],
            [1553_i16, 1556, 1559, 1562, 1565, 816],
            0_u8,
        ),
    ];
    for (classe, face, hp, mp, attrs, equip, merchant) in casos {
        let repo = Arc::new(RepoPersonagem::default());
        let bind = servidor(Arc::clone(&repo));
        let (mut stream, _) = abrir_login(&bind);
        let criar = CreateCharacter {
            slot: 2,
            mob_name: campo_nome("AutoTeste"),
            mob_class: classe,
        };
        stream.write_all(&frame(&criar)).expect("CreateCharacter");
        let (opcode, pacote) = ler_resposta(&mut stream);
        assert_eq!(opcode, Opcode::CNFNewCharacter.wire(), "classe {classe}");
        assert_eq!(pacote.len(), CNFNewCharacter::WIRE_LEN);
        assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), 30001);
        let cnf = CNFNewCharacter::decode_checked(&pacote).expect("CNFNewCharacter");
        assert_eq!(&cnf.sel.name[2][..9], b"AutoTeste", "classe {classe}");
        assert_eq!(cnf.sel.score[2].level, 0, "classe {classe} nível 1 no fio");
        assert_eq!(cnf.sel.score[2].ac, 4, "classe {classe} defesa");
        assert_eq!(cnf.sel.score[2].damage, 5, "classe {classe} dano");
        assert_eq!(
            (
                cnf.sel.score[2].max_hp,
                cnf.sel.score[2].max_mp,
                cnf.sel.score[2].hp,
                cnf.sel.score[2].mp
            ),
            (hp * 2, mp * 2, hp, mp),
            "classe {classe} status recalculado"
        );
        assert_eq!(
            [
                cnf.sel.score[2].strength,
                cnf.sel.score[2].intelligence,
                cnf.sel.score[2].dexterity,
                cnf.sel.score[2].constitution
            ],
            attrs,
            "classe {classe} atributos"
        );
        assert_eq!(
            cnf.sel.score[2].merchant, merchant,
            "classe {classe} merchant"
        );
        assert_eq!(cnf.sel.coin[2], 5_000_000, "classe {classe} ouro");
        assert_eq!(cnf.sel.exp[2], 0, "classe {classe} xp");
        let equip_sel: Vec<i16> = cnf.sel.equip[2][..7]
            .iter()
            .map(|item| item.index)
            .collect();
        let mut equip_esperado = vec![face];
        equip_esperado.extend(equip);
        assert_eq!(equip_sel, equip_esperado, "classe {classe} equipamento");
        assert_eq!(repo.nomes(), vec![String::from("AutoTeste")]);

        stream
            .write_all(&frame_character_login(2, 0))
            .expect("CharacterLogin");
        let (opcode, pacote) = ler_resposta(&mut stream);
        assert_eq!(opcode, Opcode::CNFCharacterLogin.wire(), "classe {classe}");
        let selecao =
            wyd_protocol::payload::CNFCharacterLogin::decode_checked(&pacote).expect("login");
        let mob = &selecao.mob;
        assert_eq!(&mob.mob_name[..9], b"AutoTeste", "classe {classe}");
        assert_eq!(mob.mob_name[12], 75, "classe {classe} PK neutro");
        assert_eq!(mob.class, u8::try_from(classe).expect("classe u8"));
        assert_eq!(mob.coin, 5_000_000, "classe {classe} ouro");
        assert_eq!(mob.exp, 0, "classe {classe} xp");
        assert_eq!((mob.spx, mob.spy), (2096, 2096), "classe {classe} retorno");
        assert_eq!(mob.current_score.level, 0, "classe {classe} nível");
        assert_eq!(mob.base_score.level, 0, "classe {classe} nível base");
        let status_base = (hp, mp, hp, mp);
        let status_corrente = (hp * 2, mp * 2, hp, mp);
        for (score, status) in [
            (&mob.base_score, status_base),
            (&mob.current_score, status_corrente),
        ] {
            assert_eq!(
                (score.ac, score.damage),
                (4, 5),
                "classe {classe} dano/defesa"
            );
            assert_eq!(
                (score.max_hp, score.max_mp, score.hp, score.mp),
                status,
                "classe {classe} status"
            );
            assert_eq!(
                [
                    score.strength,
                    score.intelligence,
                    score.dexterity,
                    score.constitution
                ],
                attrs,
                "classe {classe} atributos"
            );
            assert_eq!(score.merchant, merchant, "classe {classe} merchant");
        }
        let equip_mob: Vec<i16> = mob.equip[..7].iter().map(|item| item.index).collect();
        assert_eq!(equip_mob, equip_esperado, "classe {classe} equipamento");
        assert_eq!(
            (
                mob.carry[0].index,
                mob.carry[0].effect[0],
                mob.carry[1].index,
                mob.carry[1].effect[0]
            ),
            (401, [61, 120], 406, [61, 120]),
            "classe {classe} poções"
        );
        assert_eq!(mob.carry[2].index, 4130, "classe {classe} consumível 4130");
        assert_eq!(mob.carry[3].index, 4144, "classe {classe} consumível 4144");
        assert_eq!(mob.carry[63].index, 547, "classe {classe} kill mark");
        assert_eq!(
            mob.carry[63].effect,
            [[75, 0], [76, 0], [77, 0]],
            "classe {classe} efeitos do kill mark"
        );
    }
}

#[test]
fn delete_character_exige_senha_e_responde_cnf_delete() {
    let repo = Arc::new(RepoPersonagem::com(vec![resumo_de(
        31,
        AccountId::novo(7),
        &NovoPersonagem::novo(0, &campo_nome("Aprendiz"), 0).expect("domínio"),
    )]));
    let bind = servidor(Arc::clone(&repo));
    let (mut stream, _) = abrir_login(&bind);
    let mut senha = [0u8; 12];
    senha[..9].copy_from_slice(b"errada123");
    let excluir = DeleteCharacter {
        slot: 0,
        mob_name: campo_nome("Aprendiz"),
        password: senha,
    };
    stream.write_all(&frame(&excluir)).expect("DeleteCharacter");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::DeleteCharacterFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);
    assert_eq!(repo.nomes(), vec![String::from("Aprendiz")]);

    let mut senha = [0u8; 12];
    senha[..9].copy_from_slice(b"teste1234");
    let excluir = DeleteCharacter {
        slot: 0,
        mob_name: campo_nome("Aprendiz"),
        password: senha,
    };
    stream.write_all(&frame(&excluir)).expect("DeleteCharacter");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFDeleteCharacter.wire());
    assert_eq!(pacote.len(), CNFDeleteCharacter::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), 30001);
    let cnf = CNFDeleteCharacter::decode_checked(&pacote).expect("CNFDeleteCharacter");
    assert_eq!(cnf.sel.name[0], [0u8; 16]);
    assert!(repo.nomes().is_empty());
}
