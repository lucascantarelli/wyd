use std::collections::{HashMap, HashSet};
use std::io::{ErrorKind, Read};
use std::net::TcpStream;

use wyd_protocol::payload::{Action, CreateMob, PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;

pub(super) fn esperar_resposta_propria(stream: &mut TcpStream) -> Action {
    loop {
        let (opcode, pacote) = ler_resposta(stream);
        if opcode == Opcode::Action.wire() {
            let cabecalho = Header::decode(&pacote).expect("cabeçalho Action");
            if cabecalho.id == 30000 {
                return Action::decode_checked(&pacote).expect("Action próprio");
            }
            continue;
        }
        if opcode == Opcode::CreateMob.wire() {
            let mob = CreateMob::decode_checked(&pacote).expect("CreateMob no movente");
            assert_eq!(
                mob.create_type,
                CreateMob::CREATE_NORMAL,
                "CreateMob de cena no movente"
            );
        } else if opcode == Opcode::RemoveMob.wire() {
            let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob no movente");
            assert_eq!(
                remove.remove_type,
                RemoveMob::OUT_OF_VIEW,
                "RemoveMob de vista no movente"
            );
        } else if opcode == Opcode::PKInfo.wire() {
            let info = PKInfo::decode_checked(&pacote).expect("PKInfo no movente");
            assert_eq!(info.parm, PKInfo::NORMAL);
        } else {
            panic!("quadro inesperado no movente: opcode {opcode:#06x}");
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Estado {
    Fora,
    Criado,
    AcaoVista,
    Removido,
}

pub(super) fn conferir_sequencia(
    stream: &mut TcpStream,
    ids: &[u16],
    iniciais: &[Estado],
    total: usize,
    esperados: &[Estado],
    contexto: &str,
) {
    let mut estados = iniciais.to_vec();
    for _ in 0..total {
        let (opcode, pacote) = ler_resposta(stream);
        let (id, novo) = if opcode == Opcode::CreateMob.wire() {
            let cabecalho = Header::decode(&pacote).expect("cabeçalho CreateMob");
            assert_eq!(cabecalho.id, 30000, "{contexto}: CreateMob de cena");
            let mob = CreateMob::decode_checked(&pacote).expect("CreateMob");
            assert_eq!(
                mob.create_type,
                CreateMob::CREATE_NORMAL,
                "{contexto}: CreateMob normal"
            );
            (mob.mob_id, Estado::Criado)
        } else if opcode == Opcode::Action.wire() {
            let id = Header::decode(&pacote).expect("cabeçalho Action").id;
            (id, Estado::AcaoVista)
        } else if opcode == Opcode::RemoveMob.wire() {
            let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob");
            assert_eq!(
                remove.remove_type,
                RemoveMob::OUT_OF_VIEW,
                "{contexto}: RemoveMob de vista"
            );
            let id = Header::decode(&pacote).expect("cabeçalho RemoveMob").id;
            (id, Estado::Removido)
        } else {
            panic!("{contexto}: quadro inesperado opcode {opcode:#06x}");
        };
        let indice = ids
            .iter()
            .position(|item| *item == id)
            .unwrap_or_else(|| panic!("{contexto}: id inesperado {id}"));
        let permitido = match (estados[indice], opcode) {
            (Estado::Fora, op) if op == Opcode::CreateMob.wire() => true,
            (Estado::Criado | Estado::AcaoVista, op) if op == Opcode::Action.wire() => true,
            (Estado::AcaoVista, op) if op == Opcode::RemoveMob.wire() => true,
            _ => false,
        };
        assert!(
            permitido,
            "{contexto}: transição fora de ordem de {id}: estado {:?}, opcode {opcode:#06x}",
            estados[indice]
        );
        estados[indice] = novo;
    }
    assert_eq!(estados.as_slice(), esperados, "{contexto}: estado final");
    sem_quadro(stream, contexto);
}

pub(super) fn sem_quadro(stream: &mut TcpStream, contexto: &str) {
    stream.set_nonblocking(true).expect("modo não bloqueante");
    let mut byte = [0u8; 1];
    assert!(
        matches!(stream.read(&mut byte), Err(ref erro) if erro.kind() == ErrorKind::WouldBlock),
        "{contexto}: recebeu quadro extra"
    );
}

#[derive(Default)]
pub(super) struct Observador {
    visiveis: HashSet<u16>,
    pk_infos: HashSet<u16>,
    acoes: HashMap<u16, usize>,
    removidos: HashSet<u16>,
}

impl Observador {
    pub(super) fn novo() -> Self {
        Self::default()
    }

    pub(super) fn selecionar(stream: &mut TcpStream, id: u16) {
        assert_eq!(
            ler_resposta(stream).0,
            Opcode::CNFCharacterLogin.wire(),
            "primeiro quadro é o CNF próprio"
        );
        let (opcode, pacote) = ler_resposta(stream);
        assert_eq!(
            opcode,
            Opcode::CreateMob.wire(),
            "segundo quadro é o CreateMob próprio"
        );
        let proprio = CreateMob::decode_checked(&pacote).expect("CreateMob próprio");
        assert_eq!(proprio.mob_id, id);
        assert_eq!(proprio.create_type, CreateMob::CREATE_JUST_ENTERED);
        let (opcode, pacote) = ler_resposta(stream);
        assert_eq!(opcode, Opcode::PKInfo.wire(), "PKInfo próprio");
        assert_eq!(pacote.len(), PKInfo::WIRE_LEN);
        assert_eq!(Header::decode(&pacote).expect("PKInfo próprio").id, id);
        assert_eq!(
            PKInfo::decode_checked(&pacote).expect("PKInfo").parm,
            PKInfo::NORMAL
        );
    }

    pub(super) fn ler_quadro(&mut self, stream: &mut TcpStream, ids: &[u16], contexto: &str) {
        let (opcode, pacote) = ler_resposta(stream);
        if opcode == Opcode::CreateMob.wire() {
            let mob = CreateMob::decode_checked(&pacote).expect("CreateMob");
            assert_eq!(
                Header::decode(&pacote).expect("cabeçalho CreateMob").id,
                30000,
                "{contexto}: CreateMob de cena"
            );
            assert_eq!(
                mob.create_type,
                CreateMob::CREATE_NORMAL,
                "{contexto}: CreateMob normal"
            );
            assert!(
                ids.contains(&mob.mob_id),
                "{contexto}: CreateMob inesperado de {}",
                mob.mob_id
            );
            assert!(
                self.visiveis.insert(mob.mob_id),
                "{contexto}: CreateMob duplicado de {}",
                mob.mob_id
            );
        } else if opcode == Opcode::PKInfo.wire() {
            let id = Header::decode(&pacote).expect("cabeçalho PKInfo").id;
            let info = PKInfo::decode_checked(&pacote).expect("PKInfo");
            assert_eq!(info.parm, PKInfo::NORMAL, "{contexto}: PKInfo normal");
            assert!(ids.contains(&id), "{contexto}: PKInfo inesperado {id}");
            assert!(
                self.visiveis.contains(&id),
                "{contexto}: PKInfo antes do CreateMob de {id}"
            );
            assert!(
                self.pk_infos.insert(id),
                "{contexto}: PKInfo duplicado de {id}"
            );
        } else if opcode == Opcode::Action.wire() {
            let id = Header::decode(&pacote).expect("cabeçalho Action").id;
            assert!(ids.contains(&id), "{contexto}: Action inesperado {id}");
            assert!(
                self.visiveis.contains(&id),
                "{contexto}: Action antes do CreateMob de {id}"
            );
            *self.acoes.entry(id).or_default() += 1;
        } else if opcode == Opcode::RemoveMob.wire() {
            let id = Header::decode(&pacote).expect("cabeçalho RemoveMob").id;
            let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob");
            assert_eq!(
                remove.remove_type,
                RemoveMob::LOGOUT,
                "{contexto}: RemoveMob LOGOUT"
            );
            assert!(ids.contains(&id), "{contexto}: RemoveMob inesperado {id}");
            assert!(
                self.visiveis.remove(&id),
                "{contexto}: RemoveMob sem CreateMob de {id}"
            );
            self.removidos.insert(id);
        } else {
            panic!("{contexto}: quadro inesperado opcode {opcode:#06x}");
        }
    }

    pub(super) fn ler_ate_logout(
        &mut self,
        stream: &mut TcpStream,
        ids: &[u16],
        id_saida: u16,
        contexto: &str,
    ) {
        while !self.removidos.contains(&id_saida) {
            self.ler_quadro(stream, ids, contexto);
        }
    }

    pub(super) fn criou(&self, id: u16) -> bool {
        self.visiveis.contains(&id) || self.removidos.contains(&id)
    }
    pub(super) fn viu_pk_info(&self, id: u16) -> bool {
        self.pk_infos.contains(&id)
    }
    pub(super) fn acoes(&self, id: u16) -> usize {
        self.acoes.get(&id).copied().unwrap_or(0)
    }
}

pub(super) fn conferir_create_mobs(
    stream: &mut TcpStream,
    mut esperados: Vec<(u16, (u16, u16), &'static [u8])>,
    contexto: &str,
) {
    let total = esperados.len();
    for _ in 0..total {
        let (opcode, pacote) = ler_resposta(stream);
        assert_eq!(
            opcode,
            Opcode::CreateMob.wire(),
            "{contexto}: esperava CreateMob"
        );
        assert_eq!(
            Header::decode(&pacote).expect("cabeçalho CreateMob").id,
            30000,
            "{contexto}: HEADER.ID de cena no CreateMob"
        );
        let mob = CreateMob::decode_checked(&pacote).expect("CreateMob");
        assert_eq!(
            mob.create_type,
            CreateMob::CREATE_NORMAL,
            "{contexto}: CreateMob de cena normal"
        );
        let indice = esperados
            .iter()
            .position(|(id, _, _)| *id == mob.mob_id)
            .unwrap_or_else(|| panic!("{contexto}: CreateMob inesperado de {}", mob.mob_id));
        let (id, pos, nome) = esperados.remove(indice);
        assert_eq!(
            (mob.pos_x, mob.pos_y),
            pos,
            "{contexto}: posição do mob {id}"
        );
        assert_eq!(mob.name_bytes(), nome, "{contexto}: nome do mob {id}");
        let (opcode_pk, pacote_pk) = ler_resposta(stream);
        assert_eq!(
            opcode_pk,
            Opcode::PKInfo.wire(),
            "{contexto}: esperava PKInfo após CreateMob de {id}"
        );
        assert_eq!(pacote_pk.len(), PKInfo::WIRE_LEN);
        assert_eq!(
            Header::decode(&pacote_pk).expect("cabeçalho PKInfo").id,
            id,
            "{contexto}: PKInfo de {id} após CreateMob"
        );
        let info = PKInfo::decode_checked(&pacote_pk).expect("PKInfo");
        assert_eq!(info.parm, PKInfo::NORMAL, "{contexto}: PKInfo normal");
    }
    assert!(
        esperados.is_empty(),
        "{contexto}: CreateMob ausente para {:?}",
        esperados.iter().map(|(id, _, _)| *id).collect::<Vec<_>>()
    );
}
