use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::codec::keyword::{decode_in_place, encode_in_place};
use wyd_protocol::payload::{
    CNFAccountLogin, CNFCharacterLogin, CharacterLogin, CharacterLoginFail, CreateMob, WirePayload,
};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{contas_de_teste, frame_login, subir_com};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::porta::mundo::PresencaNoMundo;
use crate::porta::repositorio_sessao::RepositorioSessao;

pub(super) struct RepoSelecao {
    personagens: Vec<PersonagemResumo>,
    selecionados: Mutex<Vec<(u64, u64)>>,
    aviso: Mutex<Option<mpsc::Sender<String>>>,
}

impl RepositorioSessao for RepoSelecao {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok((login == "teste01").then_some(AccountId::novo(7)))
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        Ok(SessionSnapshot {
            session_id: SessionId::novo(11),
            account_id: conta,
            character_id: None,
            group_id: grupo,
            channel: canal,
            client_version: versao_cliente,
            opened_at_ms: 1,
            released_at_ms: None,
            released_reason: None,
        })
    }

    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        _conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        if let Ok(mut lista) = self.selecionados.lock() {
            lista.push((sessao.get(), personagem.get()));
        }
        Ok(())
    }

    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        if let Ok(mut guarda) = self.aviso.lock() {
            if let Some(aviso) = guarda.take() {
                let _ = aviso.send(format!("{}:{motivo:?}", sessao.get()));
            }
        }
        Ok(())
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok((sessao.get() == 11).then(|| SessionSnapshot {
            session_id: sessao,
            account_id: AccountId::novo(7),
            character_id: None,
            group_id: 1,
            channel: 1,
            client_version: 7662,
            opened_at_ms: 1,
            released_at_ms: None,
            released_reason: None,
        }))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        if conta.get() != 7 {
            return Ok(Vec::new());
        }
        Ok(self.personagens.clone())
    }
}

pub(super) fn personagem(slot: i16, nome: &str, id: u64) -> PersonagemResumo {
    let mut p = PersonagemResumo {
        character_id: CharacterId::novo(id),
        account_id: AccountId::novo(7),
        slot,
        name: nome.to_owned(),
        class: 3,
        level: 250,
        exp: 6_250_000,
        coin: 500_000,
        hp: 31_100,
        mp: 10_050,
        hp_max: 31_100,
        mp_max: 10_050,
        ..PersonagemResumo::default()
    };
    p.current_score.level = 250;
    p.current_score.strength = 72;
    p.equip[0].index = 1553;
    p
}

pub(super) fn frame_character_login(slot: i32, force: i32) -> Vec<u8> {
    let mut frame = vec![0u8; CharacterLogin::WIRE_LEN_CLIENTE];
    Header {
        size: frame.len() as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::CharacterLogin.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    frame[12..16].copy_from_slice(&slot.to_le_bytes());
    frame[16..20].copy_from_slice(&force.to_le_bytes());
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

pub(super) fn ler_resposta(stream: &mut TcpStream) -> (u16, Vec<u8>) {
    let mut head = [0u8; HEADER_SIZE];
    stream.read_exact(&mut head).expect("cabeçalho");
    let size = usize::from(u16::from_le_bytes([head[0], head[1]]));
    let mut pacote = vec![0u8; size];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    if size > HEADER_SIZE {
        stream
            .read_exact(&mut pacote[HEADER_SIZE..])
            .expect("corpo");
    }
    decode_in_place(&mut pacote).expect("desofusca");
    (u16::from_le_bytes([pacote[4], pacote[5]]), pacote)
}

pub(super) fn abrir_login(bind: &str) -> (TcpStream, Vec<u8>) {
    let mut stream = TcpStream::connect(bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login("teste01", "teste1234"))
        .expect("login");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    assert_eq!(pacote.len(), HEADER_SIZE + super::resposta::CORPO_CNF);
    (stream, pacote)
}

fn servidor(
    personagens: Vec<PersonagemResumo>,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    let (tx, rx) = mpsc::channel();
    let repo = Arc::new(RepoSelecao {
        personagens,
        selecionados: Mutex::new(Vec::new()),
        aviso: Mutex::new(Some(tx)),
    });
    let sessoes = Arc::new(SessoesDoCanal::nova(
        Arc::clone(&repo) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    ));
    let bind = subir_com(contas_de_teste(), Some(sessoes));
    (bind, repo, rx)
}

pub(super) fn servidor_com_presenca(
    personagens: Vec<PersonagemResumo>,
    presenca: Arc<dyn PresencaNoMundo>,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    let (tx, rx) = mpsc::channel();
    let repo = Arc::new(RepoSelecao {
        personagens,
        selecionados: Mutex::new(Vec::new()),
        aviso: Mutex::new(Some(tx)),
    });
    let sessoes = Arc::new(
        SessoesDoCanal::nova(
            Arc::clone(&repo) as Arc<dyn RepositorioSessao>,
            Canal::novo(1, 1).expect("canal"),
        )
        .com_mundo(presenca),
    );
    let bind = subir_com(contas_de_teste(), Some(sessoes));
    (bind, repo, rx)
}

#[test]
fn login_lista_personagens_e_selecao_entra_em_cena_pelo_fio() {
    let (bind, repo, liberacao) = servidor(vec![
        personagem(0, "Aprendiz", 31),
        personagem(3, "Caçadora", 33),
    ]);
    let (mut stream, cnf_pacote) = abrir_login(&bind);
    let cnf = CNFAccountLogin::decode_checked(&cnf_pacote).expect("CNFAccountLogin");
    assert_eq!(cnf.unknow_28, 1);
    assert_eq!(cnf.sel.name[0][..8], *b"Aprendiz");
    assert_eq!(cnf.sel.name[3][..8], *b"Ca\xe7adora");
    assert_eq!(cnf.sel.equip[3][0].index, 1553);
    assert_eq!(cnf.sel.coin[3], 500_000);

    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    let (opcode_cnf, pacote_cnf) = ler_resposta(&mut stream);
    assert_eq!(opcode_cnf, Opcode::CNFCharacterLogin.wire());
    assert_eq!(pacote_cnf.len(), CNFCharacterLogin::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([pacote_cnf[6], pacote_cnf[7]]), 30000);
    let cnf = CNFCharacterLogin::decode_checked(&pacote_cnf).expect("CNFCharacterLogin");
    assert_eq!(&cnf.mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(cnf.slot, 3);
    assert!(cnf.client_id > 0);

    let (opcode_mob, pacote_mob) = ler_resposta(&mut stream);
    assert_eq!(opcode_mob, Opcode::CreateMob.wire());
    assert_eq!(pacote_mob.len(), CreateMob::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([pacote_mob[6], pacote_mob[7]]), 30000);
    let mob = CreateMob::decode_checked(&pacote_mob).expect("CreateMob");
    assert_eq!(mob.create_type, CreateMob::CREATE_JUST_ENTERED);
    assert_eq!(mob.mob_id, cnf.client_id);
    assert_eq!(&mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(mob.equip[0], 1553);

    assert_eq!(
        *repo.selecionados.lock().expect("lock"),
        vec![(11, 33)],
        "seleção persistida na sessão"
    );
    drop(stream);
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
}

#[test]
fn slot_vazio_recebe_character_login_fail_header_only() {
    let (bind, _, _) = servidor(vec![personagem(0, "Aprendiz", 31)]);
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(2, 0))
        .expect("CharacterLogin inválido");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CharacterLoginFail.wire());
    assert_eq!(pacote.len(), CharacterLoginFail::WIRE_LEN);
    assert_eq!(pacote.len(), HEADER_SIZE);
}
