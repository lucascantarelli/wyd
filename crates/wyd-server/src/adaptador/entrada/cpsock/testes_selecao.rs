use std::io::Write;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{
    CNFAccountLogin, CNFCharacterLogin, CharacterLoginFail, CreateMob, PKInfo, WirePayload,
};
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, contas_de_teste, frame_character_login, ler_resposta, subir_com};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::basemob::PK_NEUTRAL;
use crate::dominio::canal::Canal;
use crate::dominio::canal_regras::PapelDoCanal;
use crate::dominio::teleporte::PonteDeTeleporte;
use crate::porta::mundo::PresencaNoMundo;
use crate::porta::repositorio_sessao::RepositorioSessao;

pub(super) struct RepoSelecao {
    personagens: Vec<PersonagemResumo>,
    selecionados: Mutex<Vec<(u64, u64)>>,
    aviso: Mutex<Option<mpsc::Sender<String>>>,
    falhar_selecao: bool,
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
        if self.falhar_selecao {
            return Err(StoreError::Unavailable { retryable: true });
        }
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
    p.current_score.max_hp = 31_100;
    p.current_score.max_mp = 10_050;
    p.current_score.hp = 31_100;
    p.current_score.mp = 10_050;
    p.current_score.attack_run = 82;
    p.current_score.strength = 72;
    p.current_score.intelligence = 60;
    p.current_score.dexterity = 135;
    p.current_score.constitution = 93;
    p.equip[0].index = 31;
    p.equip[1].index = 1553;
    p
}

impl RepoSelecao {
    pub(super) fn selecionados(&self) -> Vec<(u64, u64)> {
        self.selecionados
            .lock()
            .map(|lista| lista.clone())
            .unwrap_or_default()
    }
}

fn servidor_com_opcoes(
    personagens: Vec<PersonagemResumo>,
    presenca: Option<Arc<dyn PresencaNoMundo>>,
    falhar_selecao: bool,
    papel: Option<PapelDoCanal>,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    servidor_com_ponte(
        personagens,
        presenca,
        falhar_selecao,
        papel,
        PonteDeTeleporte::Desligada,
    )
}

pub(super) fn servidor_com_ponte(
    personagens: Vec<PersonagemResumo>,
    presenca: Option<Arc<dyn PresencaNoMundo>>,
    falhar_selecao: bool,
    papel: Option<PapelDoCanal>,
    ponte: PonteDeTeleporte,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    let (tx, rx) = mpsc::channel();
    let repo = Arc::new(RepoSelecao {
        personagens,
        selecionados: Mutex::new(Vec::new()),
        aviso: Mutex::new(Some(tx)),
        falhar_selecao,
    });
    let mut sessoes = SessoesDoCanal::nova(
        Arc::clone(&repo) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    if let Some(presenca) = presenca {
        sessoes = sessoes.com_mundo(presenca);
    }
    if let Some(papel) = papel {
        sessoes = sessoes.com_papel_sobrescrito(Some(papel));
    }
    sessoes = sessoes.com_ponte_de_teleporte(ponte);
    let bind = subir_com(contas_de_teste(), Some(Arc::new(sessoes)));
    (bind, repo, rx)
}

pub(super) fn servidor_com(
    personagens: Vec<PersonagemResumo>,
    presenca: Option<Arc<dyn PresencaNoMundo>>,
    falhar_selecao: bool,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    servidor_com_opcoes(personagens, presenca, falhar_selecao, None)
}

pub(super) fn servidor_com_papel(
    personagens: Vec<PersonagemResumo>,
    papel: PapelDoCanal,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    servidor_com_opcoes(personagens, None, false, Some(papel))
}

fn servidor(
    personagens: Vec<PersonagemResumo>,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    servidor_com(personagens, None, false)
}

pub(super) fn servidor_com_presenca(
    personagens: Vec<PersonagemResumo>,
    presenca: Arc<dyn PresencaNoMundo>,
) -> (String, mpsc::Receiver<String>) {
    let (bind, _repo, rx) = servidor_com(personagens, Some(presenca), false);
    (bind, rx)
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
    assert_eq!(cnf.sel.equip[3][0].index, 31, "rosto no slot 0");
    assert_eq!(cnf.sel.equip[3][1].index, 1553, "armadura no slot 1");
    assert_eq!(cnf.sel.score[3].level, 249, "250 no banco vira 249 no fio");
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
    assert_eq!(cnf.mob.mob_name[12], PK_NEUTRAL, "PK neutro no nome");
    assert_eq!(cnf.mob.current_score.level, 249);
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
    assert_eq!(mob.mob_name[12], PK_NEUTRAL, "PK neutro no CreateMob");
    assert_eq!(mob.level, 249);
    assert_eq!(mob.equip[0], 31);
    assert_eq!(mob.equip[1], 1553);

    let (opcode_pk, pacote_pk) = ler_resposta(&mut stream);
    assert_eq!(opcode_pk, Opcode::PKInfo.wire());
    assert_eq!(
        u16::from_le_bytes([pacote_pk[6], pacote_pk[7]]),
        cnf.client_id
    );
    let pk = PKInfo::decode_checked(&pacote_pk).expect("PKInfo");
    assert_eq!(pk.parm, PKInfo::NORMAL);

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
