use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::keyword::encode_in_place;
use wyd_protocol::payload::{Action, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::testes_selecao::{
    abrir_login, frame_character_login, ler_resposta, personagem, servidor_com_presenca,
};
use crate::porta::mundo::PresencaNoMundo;

#[derive(Default)]
struct PresencaFalsa {
    entradas: Mutex<Vec<(u64, u64, Ponto)>>,
    movimentos: Mutex<Vec<(u64, Ponto)>>,
    saidas: Mutex<Vec<u64>>,
}

impl PresencaNoMundo for PresencaFalsa {
    fn entrar(
        &self,
        sessao: SessionId,
        _conta: AccountId,
        personagem: CharacterId,
        posicao: Ponto,
    ) -> Result<(), String> {
        self.entradas
            .lock()
            .expect("entradas")
            .push((sessao.get(), personagem.get(), posicao));
        Ok(())
    }

    fn sair(&self, sessao: SessionId) {
        self.saidas.lock().expect("saídas").push(sessao.get());
    }

    fn mover(&self, sessao: SessionId, destino: Ponto) -> Result<Ponto, String> {
        self.movimentos
            .lock()
            .expect("movimentos")
            .push((sessao.get(), destino));
        Ok(destino)
    }
}

fn frame_action(pos_x: i16, pos_y: i16, target_x: i16, target_y: i16, tick: u32) -> Vec<u8> {
    let action = Action {
        pos_x,
        pos_y,
        effect: 0,
        speed: 4,
        route: [0u8; 24],
        target_x,
        target_y,
    };
    let mut frame = vec![0u8; Action::WIRE_LEN];
    action.encode_into(&mut frame).expect("corpo Action");
    Header {
        size: Action::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Action.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho Action");
    encode_in_place(&mut frame, 0).expect("ofuscação Action");
    frame
}

#[test]
fn selecao_entra_no_mundo_e_action_responde_com_tick_e_posicao() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 4;
    escolhido.pos_y = 5;
    let (bind, _repo, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    let (opcode_cnf, _) = ler_resposta(&mut stream);
    assert_eq!(opcode_cnf, Opcode::CNFCharacterLogin.wire());
    let (opcode_mob, _) = ler_resposta(&mut stream);
    assert_eq!(opcode_mob, Opcode::CreateMob.wire());
    assert_eq!(
        *presenca.entradas.lock().expect("entradas"),
        vec![(11, 33, Ponto::novo(4, 5))],
        "seleção cria a entidade com a posição inicial"
    );

    stream
        .write_all(&frame_action(4, 5, 9, 8, 77))
        .expect("Action");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    assert_eq!(pacote.len(), Action::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho da resposta");
    assert_eq!(cabecalho.id, 30000, "resposta de cena");
    assert_eq!(cabecalho.client_tick, 77, "ClientTick ecoado");
    let resposta = Action::decode_checked(&pacote).expect("Action de resposta");
    assert_eq!((resposta.pos_x, resposta.pos_y), (9, 8));
    assert_eq!((resposta.target_x, resposta.target_y), (9, 8));
    assert_eq!(resposta.speed, 4);
    assert_eq!(
        *presenca.movimentos.lock().expect("movimentos"),
        vec![(11, Ponto::novo(9, 8))]
    );

    drop(stream);
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
    let prazo = Instant::now() + Duration::from_secs(5);
    loop {
        if *presenca.saidas.lock().expect("saídas") == vec![11] {
            break;
        }
        assert!(Instant::now() < prazo, "saída da sessão não registrada");
        std::thread::yield_now();
    }
}
