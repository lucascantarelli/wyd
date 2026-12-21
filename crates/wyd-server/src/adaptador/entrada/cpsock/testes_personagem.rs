use std::io::Write;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{PersonagemResumo, ScoreResumo};
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{
    CNFDeleteCharacter, CNFNewCharacter, CreateCharacter, DeleteCharacter, WirePayload,
};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, contas_de_teste, frame_character_login, ler_resposta, subir_com};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::dominio::personagem::{normalizar_nome, NovoPersonagem};
use crate::porta::repositorio_sessao::RepositorioSessao;

#[derive(Default)]
struct RepoPersonagem {
    estado: Mutex<(Vec<PersonagemResumo>, u64)>,
}

impl RepoPersonagem {
    fn com(personagens: Vec<PersonagemResumo>) -> Self {
        Self {
            estado: Mutex::new((personagens, 100)),
        }
    }

    fn nomes(&self) -> Vec<String> {
        self.estado
            .lock()
            .map(|guardado| guardado.0.iter().map(|p| p.name.clone()).collect())
            .unwrap_or_default()
    }
}

fn resumo_de(id: u64, conta: AccountId, novo: &NovoPersonagem) -> PersonagemResumo {
    let ficha = novo.ficha();
    let hp_max = novo.hp_max();
    let mp_max = novo.mp_max();
    let mut p = PersonagemResumo {
        character_id: CharacterId::novo(id),
        account_id: conta,
        slot: novo.slot,
        name: novo.nome.clone(),
        class: novo.codigo_classe(),
        level: 1,
        hp: hp_max,
        mp: mp_max,
        hp_max,
        mp_max,
        ..PersonagemResumo::default()
    };
    p.current_score = ScoreResumo {
        level: 1,
        max_hp: hp_max,
        max_mp: mp_max,
        hp: hp_max,
        mp: mp_max,
        strength: i16::try_from(ficha.forca).unwrap_or(0),
        intelligence: i16::try_from(ficha.inteligencia).unwrap_or(0),
        dexterity: i16::try_from(ficha.destreza).unwrap_or(0),
        constitution: i16::try_from(ficha.constituicao).unwrap_or(0),
        ..ScoreResumo::default()
    };
    p.equip[0].index = novo.face();
    p
}

impl RepositorioSessao for RepoPersonagem {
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
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
    ) -> Result<(), StoreError> {
        Ok(())
    }

    fn liberar_sessao(&self, _sessao: SessionId, _motivo: ReleaseReason) -> Result<(), StoreError> {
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
        Ok(self
            .estado
            .lock()
            .map(|guardado| guardado.0.clone())
            .unwrap_or_default())
    }

    fn criar_personagem(
        &self,
        conta: AccountId,
        novo: NovoPersonagem,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        let mut guardado = self
            .estado
            .lock()
            .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
        let colide = guardado
            .0
            .iter()
            .any(|p| p.slot == novo.slot || p.name.eq_ignore_ascii_case(&novo.nome));
        if colide {
            return Err(StoreError::InvariantViolation(InvariantViolation::Other));
        }
        guardado.1 += 1;
        let resumo = resumo_de(guardado.1, conta, &novo);
        guardado.0.push(resumo);
        Ok(guardado.0.clone())
    }

    fn excluir_personagem(
        &self,
        conta: AccountId,
        slot: i16,
        nome: &str,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        if conta.get() != 7 {
            return Err(StoreError::NotFound);
        }
        let mut guardado = self
            .estado
            .lock()
            .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
        let antes = guardado.0.len();
        guardado
            .0
            .retain(|p| !(p.slot == slot && normalizar_nome(&p.name) == normalizar_nome(nome)));
        if guardado.0.len() == antes {
            return Err(StoreError::NotFound);
        }
        Ok(guardado.0.clone())
    }
}

fn servidor(repo: Arc<RepoPersonagem>) -> String {
    let sessoes = SessoesDoCanal::nova(
        repo as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    subir_com(contas_de_teste(), Some(Arc::new(sessoes)))
}

fn frame<T: WirePayload>(payload: &T) -> Vec<u8> {
    let mut frame = vec![0u8; T::WIRE_LEN];
    Header {
        size: T::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: T::OPCODE.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    payload.encode_into(&mut frame).expect("corpo");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

fn campo_nome(nome: &str) -> [u8; 16] {
    let mut campo = [0u8; 16];
    campo[..nome.len()].copy_from_slice(nome.as_bytes());
    campo
}

#[test]
fn create_character_do_fio_persiste_e_responde_cnf_new_character() {
    let repo = Arc::new(RepoPersonagem::default());
    let bind = servidor(Arc::clone(&repo));
    let (mut stream, _) = abrir_login(&bind);
    let criar = CreateCharacter {
        slot: 2,
        mob_name: campo_nome("AutoTeste"),
        mob_class: 3,
    };
    stream.write_all(&frame(&criar)).expect("CreateCharacter");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFNewCharacter.wire());
    assert_eq!(pacote.len(), CNFNewCharacter::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), 30001);
    let cnf = CNFNewCharacter::decode_checked(&pacote).expect("CNFNewCharacter");
    assert_eq!(&cnf.sel.name[2][..9], b"AutoTeste");
    assert_eq!(cnf.sel.score[2].level, 0, "nível 1 no banco sai 0 no fio");
    assert_eq!(cnf.sel.score[2].max_hp, 77);
    assert_eq!(cnf.sel.equip[2][0].index, 31);
    assert_eq!(repo.nomes(), vec![String::from("AutoTeste")]);

    stream
        .write_all(&frame(&criar))
        .expect("CreateCharacter duplicado");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::NewCharacterFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);

    stream
        .write_all(&frame_character_login(2, 0))
        .expect("CharacterLogin");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let selecao = wyd_protocol::payload::CNFCharacterLogin::decode_checked(&pacote).expect("login");
    assert_eq!(&selecao.mob.mob_name[..9], b"AutoTeste");
    assert_eq!(selecao.mob.mob_name[12], 75, "PK neutro");
    assert_eq!(selecao.mob.current_score.level, 0);
}

#[test]
fn delete_character_exige_senha_e_responde_cnf_delete() {
    let repo = Arc::new(RepoPersonagem::com(vec![resumo_de(
        31,
        AccountId::novo(7),
        &NovoPersonagem::novo(0, &campo_nome("Aprendiz"), 0).expect("domínio"),
    )]));
    let bind = servidor(Arc::clone(&repo));
    let (mut stream, _) = abrir_login(&bind);
    let mut senha = [0u8; 12];
    senha[..9].copy_from_slice(b"errada123");
    let excluir = DeleteCharacter {
        slot: 0,
        mob_name: campo_nome("Aprendiz"),
        password: senha,
    };
    stream.write_all(&frame(&excluir)).expect("DeleteCharacter");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::DeleteCharacterFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);
    assert_eq!(repo.nomes(), vec![String::from("Aprendiz")]);

    let mut senha = [0u8; 12];
    senha[..9].copy_from_slice(b"teste1234");
    let excluir = DeleteCharacter {
        slot: 0,
        mob_name: campo_nome("Aprendiz"),
        password: senha,
    };
    stream.write_all(&frame(&excluir)).expect("DeleteCharacter");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFDeleteCharacter.wire());
    assert_eq!(pacote.len(), CNFDeleteCharacter::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), 30001);
    let cnf = CNFDeleteCharacter::decode_checked(&pacote).expect("CNFDeleteCharacter");
    assert_eq!(cnf.sel.name[0], [0u8; 16]);
    assert!(repo.nomes().is_empty());
}
