use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{CNFCharacterLogin, ChangeCity, CreateMob, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, frame_character_login, ler_resposta};
use super::testes_movimento::{aguardar_saida, PresencaFalsa};
use super::testes_selecao::{personagem, servidor_com_presenca};

fn frame_change_city(parm: i32, tick: u32, key_word: u8) -> Vec<u8> {
    let change = ChangeCity { parm };
    let mut frame = vec![0u8; ChangeCity::WIRE_LEN];
    change.encode_into(&mut frame).expect("corpo ChangeCity");
    Header {
        size: ChangeCity::WIRE_LEN as u16,
        key_word,
        checksum: 0,
        message_type: Opcode::ChangeCity.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho ChangeCity");
    encode_in_place(&mut frame, key_word).expect("ofuscação ChangeCity");
    frame
}

#[test]
fn change_city_registra_log_e_nao_responde_nem_muda_merchant() {
    assert_eq!(
        super::cidade::campos_log(Some(11), 0),
        "result=change_city sessao=11 parm=0"
    );

    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.class = 1;
    escolhido.pos_x = 4;
    escolhido.pos_y = 5;
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire()
    );
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    let antes = CreateMob::decode_checked(&pacote).expect("CreateMob inicial");
    assert_eq!(antes.merchant, 16);
    assert_eq!(ler_resposta(&mut stream).0, Opcode::PKInfo.wire());

    stream
        .write_all(&frame_change_city(0, 123, 6))
        .expect("ChangeCity");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("segundo CharacterLogin");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(
        opcode,
        Opcode::CNFCharacterLogin.wire(),
        "ChangeCity não emite resposta"
    );
    let depois = CNFCharacterLogin::decode_checked(&pacote).expect("CNF depois");
    assert_eq!(depois.mob.current_score.merchant, 16, "Merchant não muda");

    assert!(
        presenca.movimentos.lock().expect("movimentos").is_empty(),
        "ChangeCity não move a entidade"
    );
    assert!(
        presenca.teleportes.lock().expect("teleportes").is_empty(),
        "ChangeCity não teleporta"
    );
    assert_eq!(
        presenca.entradas.lock().expect("entradas").len(),
        1,
        "CharacterLogin repetido não reentra no mundo"
    );
    assert_eq!(
        presenca
            .posicoes
            .lock()
            .expect("posições")
            .get(&11)
            .copied(),
        Some(Ponto::novo(4, 5)),
        "posição não muda"
    );

    drop(stream);
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
    aguardar_saida(&presenca, 11);
}
