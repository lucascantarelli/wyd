//! Apoio dos loopbacks de vida: relógio fixo, frames e leitura de quadros.

use std::net::TcpStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{SendItem, SetHpMp, UpdateScore, UseItem, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::suporte::personagem_de;
use crate::porta::relogio::RelogioDeParede;

pub(super) struct RelogioFixoMs(AtomicU64);

impl RelogioFixoMs {
    pub(super) fn novo(ms: u64) -> Arc<Self> {
        Arc::new(Self(AtomicU64::new(ms)))
    }

    pub(super) fn definir(&self, ms: u64) {
        self.0.store(ms, Ordering::SeqCst);
    }
}

impl RelogioDeParede for RelogioFixoMs {
    fn agora_segundos(&self) -> i64 {
        i64::try_from(self.agora_milissegundos() / 1000).unwrap_or(i64::MAX)
    }

    fn agora_milissegundos(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

pub(super) fn frame_use_item(sour_type: i32, sour_pos: i32, tick: u32) -> Vec<u8> {
    let uso = UseItem {
        sour_type,
        sour_pos,
        dest_type: 0,
        dest_pos: 0,
        grid_x: 0,
        grid_y: 0,
        warp_id: 0,
    };
    let mut frame = vec![0u8; UseItem::WIRE_LEN];
    uso.encode_into(&mut frame).expect("corpo UseItem");
    Header {
        size: u16::try_from(UseItem::WIRE_LEN).expect("tamanho"),
        key_word: 0,
        checksum: 0,
        message_type: Opcode::UseItem.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho UseItem");
    encode_in_place(&mut frame, 0).expect("ofuscação UseItem");
    frame
}

pub(super) fn personagem_com_vida(
    nome: &str,
    id: u64,
    conta: u64,
    hp: i32,
    mp: i32,
    hp_max: i32,
    mp_max: i32,
) -> PersonagemResumo {
    let mut p = personagem_de(nome, id, conta, (2300, 2300), hp, 50);
    p.level = 1;
    p.exp = 0;
    p.coin = 0;
    p.hp = hp;
    p.mp = mp;
    p.hp_max = hp_max;
    p.mp_max = mp_max;
    p.current_score.level = 1;
    p.base_score.level = 1;
    p.current_score.hp = hp;
    p.current_score.mp = mp;
    p.current_score.max_hp = hp_max;
    p.current_score.max_mp = mp_max;
    p
}

pub(super) fn ler_send_item(stream: &mut TcpStream) -> (Header, SendItem) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::SendItem.wire(), "SendItem");
    assert_eq!(pacote.len(), SendItem::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho SendItem");
    let item = SendItem::decode_checked(&pacote).expect("SendItem");
    (cabecalho, item)
}

pub(super) fn ler_set_hpmp(stream: &mut TcpStream) -> (Header, SetHpMp) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::SetHpMp.wire(), "SetHpMp");
    assert_eq!(pacote.len(), SetHpMp::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho SetHpMp");
    let hpmp = SetHpMp::decode_checked(&pacote).expect("SetHpMp");
    (cabecalho, hpmp)
}

pub(super) fn ler_update_score(stream: &mut TcpStream) -> (Header, UpdateScore) {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::UpdateScore.wire(), "UpdateScore");
    assert_eq!(pacote.len(), UpdateScore::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho UpdateScore");
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    (cabecalho, score)
}
