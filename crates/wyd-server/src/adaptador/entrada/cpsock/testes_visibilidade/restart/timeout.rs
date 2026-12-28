//! Loopback do timeout ocioso curto contra o morto: a sessão morta renova o
//! prazo até o respawn; depois de viva, o timeout normal segue fechando.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use wyd_net::adaptador::tokio::RelogioTokio;
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_protocol::payload::{PKInfo, RemoveMob, UpdateScore, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::testes::frame_restart;
use super::super::super::visibilidade::CentralDeCena;
use super::super::combate::atacar_one;
use super::super::repo::servidor_de_combate_dois_com_rede;
use super::super::suporte::{
    abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, personagem_de, selecionar,
};

pub(super) fn espera_sem_fechar(stream: &mut TcpStream, espera: Duration) {
    stream.set_read_timeout(Some(espera)).expect("timeout");
    let mut byte = [0u8; 1];
    match stream.read(&mut byte) {
        Err(erro)
            if matches!(
                erro.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ) => {}
        Ok(0) => panic!("conexão do morto fechou pelo timeout ocioso"),
        Ok(n) => panic!("quadro inesperado do morto: {n} byte(s)"),
        Err(erro) => panic!("leitura inesperada do morto: {erro}"),
    }
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
}

pub(super) fn espera_fechada(stream: &mut TcpStream, espera: Duration) {
    stream.set_read_timeout(Some(espera)).expect("timeout");
    let mut byte = [0u8; 1];
    match stream.read(&mut byte) {
        Ok(0) => {}
        Ok(n) => panic!("servidor deveria fechar a sessão viva: {n} byte(s)"),
        Err(erro)
            if matches!(
                erro.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::BrokenPipe
            ) => {}
        Err(erro) => panic!("leitura inesperada da sessão viva: {erro}"),
    }
}

#[test]
fn morto_nao_e_desconectado_pelo_timeout_ocioso_e_renasce_depois() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let alvo = personagem_de("Caçadora", 34, 8, (2118, 2100), 10, 0);
    let perfil = PerfilDeRede {
        timeout_handshake_ms: 1_000,
        timeout_ocioso_ms: 300,
        ..PerfilDeRede::medido()
    };
    let cena = Arc::new(CentralDeCena::nova());
    let renovacao = cena.observar_renovacao_ociosidade();
    let (bind, _comercio, _sessoes) = servidor_de_combate_dois_com_rede(
        atacante,
        alvo,
        perfil,
        Arc::new(RelogioTokio::novo()),
        cena,
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2118, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 921);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    let sessao = renovacao
        .recv_timeout(Duration::from_secs(2))
        .expect("timeout do morto renovado");
    assert_eq!(sessao.get(), 12);

    espera_sem_fechar(&mut b, Duration::from_millis(450));
    b.write_all(&frame_restart(922, 9)).expect("Restart de B");
    let (opcode, pacote) = super::super::super::testes::ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (_, _) = super::super::super::testes::ler_resposta(&mut b);
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut b, 12);
    assert_eq!(action.effect, 1);
    assert_eq!(
        super::super::super::testes::ler_resposta(&mut b).0,
        Opcode::UpdateEtc.wire()
    );

    espera_fechada(&mut b, Duration::from_secs(2));
    drop((a, b));
}
