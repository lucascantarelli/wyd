use std::collections::HashMap;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::cidade_valida;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Action, WirePayload};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, frame_character_login, ler_resposta};
use super::testes_selecao::{personagem, servidor_com_presenca};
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
        if let Some(cidade) = cidade.filter(|&id| cidade_valida(id)) {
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

fn frame_action_sem_corpo() -> Vec<u8> {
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

#[test]
fn selecao_entra_no_mundo_e_action_responde_com_tick_e_posicao() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 4;
    escolhido.pos_y = 5;
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    let (opcode_cnf, _) = ler_resposta(&mut stream);
    assert_eq!(opcode_cnf, Opcode::CNFCharacterLogin.wire());
    let (opcode_mob, _) = ler_resposta(&mut stream);
    assert_eq!(opcode_mob, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(&mut stream).0, Opcode::PKInfo.wire());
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
    assert_eq!(
        resposta.speed, 2,
        "speed 4 do cliente é limitado ao attack_run 82 do personagem"
    );
    assert_eq!(
        *presenca.movimentos.lock().expect("movimentos"),
        vec![(11, Ponto::novo(9, 8), 2)],
        "a velocidade efetiva do servidor chega à presença no mundo"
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

#[test]
fn action_usa_attack_run_acima_do_speed_do_cliente() {
    let presenca = Arc::new(PresencaFalsa::default());
    let mut escolhido = personagem(3, "Caçadora", 33);
    escolhido.pos_x = 4;
    escolhido.pos_y = 5;
    escolhido.current_score.attack_run = 6;
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    for opcode in [Opcode::CNFCharacterLogin, Opcode::CreateMob, Opcode::PKInfo] {
        assert_eq!(ler_resposta(&mut stream).0, opcode.wire());
    }

    stream
        .write_all(&frame_action(4, 5, 9, 8, 77))
        .expect("Action");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::Action.wire());
    let resposta = Action::decode_checked(&pacote).expect("Action de resposta");
    assert_eq!(
        resposta.speed, 6,
        "servidor usa o attack_run, não o speed 4"
    );
    assert_eq!(
        *presenca.movimentos.lock().expect("movimentos"),
        vec![(11, Ponto::novo(9, 8), 6)]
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

#[test]
fn action_invalido_e_movimento_recusado_nao_respondem_e_sessao_continua() {
    let presenca = Arc::new(PresencaFalsa {
        recusar_movimento: true,
        ..PresencaFalsa::default()
    });
    let escolhido = personagem(3, "Caçadora", 33);
    let (bind, liberacao) = servidor_com_presenca(vec![escolhido], presenca.clone());
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire()
    );
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CreateMob.wire());
    assert_eq!(ler_resposta(&mut stream).0, Opcode::PKInfo.wire());

    stream
        .write_all(&frame_action_sem_corpo())
        .expect("Action inválido");
    stream
        .write_all(&frame_action(0, 0, 9, 8, 78))
        .expect("Action recusado");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("segundo CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire(),
        "falhas de Action não emitem resposta"
    );
    assert_eq!(
        *presenca.movimentos.lock().expect("movimentos"),
        vec![(11, Ponto::novo(9, 8), 2)],
        "corpo inválido não chega ao mundo"
    );
    assert_eq!(
        presenca.entradas.lock().expect("entradas").len(),
        1,
        "CharacterLogin repetido não reentra no mundo"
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
