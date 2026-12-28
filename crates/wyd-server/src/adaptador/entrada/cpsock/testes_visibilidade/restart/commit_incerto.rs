//! Loopback de `AttackTwo` com dois alvos mortos: a persistência do primeiro
//! devolve `CommitUncertain`, o segundo recebe o ack de morte e renasce.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{PKInfo, RemoveMob, SetHpMp, UpdateEtc, UpdateScore, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::testes::{frame_restart, ler_resposta};
use super::super::combate::atacar_two;
use super::super::repo::servidor_de_combate_com_comercio;
use super::super::suporte::{
    abrir, ler_action, ler_pk_info, ler_remove_mob, personagem_de, selecionar,
};

fn drenar_apresentacoes(stream: &mut TcpStream, quantidade: usize) {
    for _ in 0..quantidade {
        assert_eq!(ler_resposta(stream).0, Opcode::CreateMob.wire());
        assert_eq!(ler_resposta(stream).0, Opcode::PKInfo.wire());
    }
}

fn espera_fechada(stream: &mut TcpStream) {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    let mut byte = [0u8; 1];
    match stream.read(&mut byte) {
        Ok(0) => {}
        Ok(n) => panic!("atacante deveria fechar sem responder: {n} byte(s)"),
        Err(erro)
            if matches!(
                erro.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::BrokenPipe
            ) => {}
        Err(erro) => panic!("leitura inesperada do atacante: {erro}"),
    }
}

#[test]
fn commit_incerto_no_primeiro_alvo_ainda_entrega_ack_e_respawn_do_segundo() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo_b = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let alvo_c = personagem_de("Guerreiro", 35, 9, (2116, 2102), 10, 0);
    let (bind, comercio) = servidor_de_combate_com_comercio(
        atacante,
        alvo_b,
        alvo_c,
        CatalogoDeHabilidades::default(),
    );
    comercio.falhar_hp_uma_vez(34, StoreError::CommitUncertain);
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    let mut c = abrir(&bind, "teste03");
    selecionar(&mut a);
    selecionar(&mut b);
    drenar_apresentacoes(&mut a, 1);
    drenar_apresentacoes(&mut b, 1);
    selecionar(&mut c);
    drenar_apresentacoes(&mut a, 1);
    drenar_apresentacoes(&mut b, 1);
    drenar_apresentacoes(&mut c, 2);

    atacar_two(&mut a, [12, 13], 1001);
    espera_fechada(&mut a);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    ler_remove_mob(&mut c, 12, RemoveMob::DEATH);
    ler_remove_mob(&mut c, 13, RemoveMob::DEATH);

    c.write_all(&frame_restart(1002, 9)).expect("Restart de C");
    let (opcode, pacote) = ler_resposta(&mut c);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (opcode, pacote) = ler_resposta(&mut c);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    assert_eq!(SetHpMp::decode_checked(&pacote).expect("SetHpMp").hp, 2);
    ler_pk_info(&mut c, 13, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut c, 13);
    assert_eq!(action.effect, 1);
    let (opcode, pacote) = ler_resposta(&mut c);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);

    assert_eq!(
        comercio
            .personagem_persistido(35)
            .expect("segundo alvo persistido")
            .hp,
        2,
        "o segundo alvo renasceu com HP 2"
    );
    assert!(
        comercio
            .personagem_persistido(34)
            .is_none_or(|item| item.hp == 10),
        "o HP 0 do primeiro alvo não foi confirmado quando o COMMIT ficou incerto"
    );
    drop((a, b, c));
}
