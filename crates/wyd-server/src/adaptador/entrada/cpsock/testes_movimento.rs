use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Action, WirePayload};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use crate::dominio::cidade::spawn_de;
use crate::dominio::teleporte::Teleporte;
use crate::porta::mundo::PresencaNoMundo;

#[derive(Default)]
pub(super) struct PresencaFalsa {
    pub(super) entradas: Mutex<Vec<(u64, u64, Ponto)>>,
    pub(super) movimentos: Mutex<Vec<(u64, Ponto, u32)>>,
    pub(super) teleportes: Mutex<Vec<(u64, Ponto)>>,
    pub(super) posicoes: Mutex<HashMap<u64, Ponto>>,
    pub(super) ultima_cidade: Mutex<HashMap<u64, i16>>,
    pub(super) saidas: Mutex<Vec<u64>>,
    pub(super) recusar_movimento: bool,
    pub(super) recusar_teleporte: bool,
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
        self.posicoes
            .lock()
            .expect("posições")
            .insert(sessao.get(), posicao);
        Ok(())
    }

    fn sair(&self, sessao: SessionId) {
        self.saidas.lock().expect("saídas").push(sessao.get());
        self.posicoes
            .lock()
            .expect("posições")
            .remove(&sessao.get());
    }

    fn mover(&self, sessao: SessionId, destino: Ponto) -> Result<Ponto, String> {
        self.mover_com_velocidade(sessao, destino, 0)
    }

    fn mover_com_velocidade(
        &self,
        sessao: SessionId,
        destino: Ponto,
        velocidade: u32,
    ) -> Result<Ponto, String> {
        self.movimentos
            .lock()
            .expect("movimentos")
            .push((sessao.get(), destino, velocidade));
        if self.recusar_movimento {
            return Err(String::from("movimento recusado"));
        }
        self.posicoes
            .lock()
            .expect("posições")
            .insert(sessao.get(), destino);
        Ok(destino)
    }

    fn posicao(&self, sessao: SessionId) -> Result<Ponto, String> {
        self.posicoes
            .lock()
            .expect("posições")
            .get(&sessao.get())
            .copied()
            .ok_or_else(|| String::from("sessão sem entidade no mundo"))
    }

    fn ultima_cidade(&self, sessao: SessionId) -> Option<i16> {
        self.ultima_cidade
            .lock()
            .expect("última cidade")
            .get(&sessao.get())
            .copied()
    }

    fn registrar_ultima_cidade(&self, sessao: SessionId, cidade: Option<i16>) {
        if let Some(cidade) = cidade.filter(|&id| spawn_de(id).is_some()) {
            self.ultima_cidade
                .lock()
                .expect("última cidade")
                .insert(sessao.get(), cidade);
        }
    }

    fn teleportar(&self, sessao: SessionId, destino: Ponto) -> Result<Teleporte, String> {
        self.teleportes
            .lock()
            .expect("teleportes")
            .push((sessao.get(), destino));
        if self.recusar_teleporte {
            return Err(String::from("teleporte recusado"));
        }
        let origem = self.posicao(sessao)?;
        self.posicoes
            .lock()
            .expect("posições")
            .insert(sessao.get(), destino);
        Ok(Teleporte { origem, destino })
    }
}

pub(super) fn frame_action(
    pos_x: i16,
    pos_y: i16,
    target_x: i16,
    target_y: i16,
    tick: u32,
) -> Vec<u8> {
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

pub(super) fn frame_action_sem_corpo() -> Vec<u8> {
    let mut frame = vec![0u8; HEADER_SIZE];
    Header {
        size: HEADER_SIZE as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Action.wire(),
        id: 1,
        client_tick: 5,
    }
    .encode(&mut frame)
    .expect("cabeçalho Action inválido");
    encode_in_place(&mut frame, 0).expect("ofuscação Action inválida");
    frame
}

pub(super) fn aguardar_saida(presenca: &PresencaFalsa, sessao: u64) {
    let prazo = Instant::now() + Duration::from_secs(5);
    loop {
        if *presenca.saidas.lock().expect("saídas") == vec![sessao] {
            break;
        }
        assert!(Instant::now() < prazo, "saída da sessão não registrada");
        std::thread::yield_now();
    }
}
