use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo, ScoreResumo};
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::header::Header;

use super::testes::{contas_de_teste, subir_com};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::dominio::personagem::{normalizar_nome, NovoPersonagem};
use crate::porta::repositorio_sessao::RepositorioSessao;

#[derive(Default)]
pub(crate) struct RepoPersonagem {
    estado: Mutex<(Vec<PersonagemResumo>, u64)>,
}

impl RepoPersonagem {
    pub(crate) fn com(personagens: Vec<PersonagemResumo>) -> Self {
        Self {
            estado: Mutex::new((personagens, 100)),
        }
    }

    pub(crate) fn nomes(&self) -> Vec<String> {
        self.estado
            .lock()
            .map(|guardado| guardado.0.iter().map(|p| p.name.clone()).collect())
            .unwrap_or_default()
    }
}

pub(crate) fn score_inicial(
    mut score: ScoreResumo,
    hp_max: i32,
    mp_max: i32,
    ficha: wyd_core::dominio::personagem::Ficha,
) -> ScoreResumo {
    score.level = 1;
    score.max_hp = hp_max;
    score.max_mp = mp_max;
    score.hp = hp_max;
    score.mp = mp_max;
    score.strength = i16::try_from(ficha.forca).unwrap_or(0);
    score.intelligence = i16::try_from(ficha.inteligencia).unwrap_or(0);
    score.dexterity = i16::try_from(ficha.destreza).unwrap_or(0);
    score.constitution = i16::try_from(ficha.constituicao).unwrap_or(0);
    score
}

pub(crate) fn resumo_de(id: u64, conta: AccountId, novo: &NovoPersonagem) -> PersonagemResumo {
    let ficha = novo.ficha();
    let mob = novo.base_mob();
    let hp_max = novo.hp_max();
    let mp_max = novo.mp_max();
    let mut p = PersonagemResumo {
        character_id: CharacterId::novo(id),
        account_id: conta,
        slot: novo.slot,
        name: novo.nome.clone(),
        class: novo.codigo_classe(),
        level: 1,
        exp: 0,
        coin: mob.coin,
        magic: mob.magic,
        learned_skill_mask: mob.learned_skill,
        score_bonus: mob.score_bonus,
        special_bonus: mob.special_bonus,
        skill_bonus: mob.skill_bonus,
        critical: mob.critical,
        save_mana: mob.save_mana,
        hp: hp_max,
        mp: mp_max,
        hp_max,
        mp_max,
        regen_hp: mob.regen_hp,
        regen_mp: mob.regen_mp,
        resist: mob.resist,
        special: mob.current_score.special,
        short_skill: mob.skill_bar,
        base_score: score_inicial(mob.base_score, hp_max, mp_max, ficha),
        current_score: score_inicial(mob.current_score, hp_max, mp_max, ficha),
        ..PersonagemResumo::default()
    };
    for item in novo.itens_iniciais() {
        let resumo = ItemResumo {
            index: item.item_index,
            qty: item.qty,
            ..ItemResumo::VAZIO
        };
        match item.slot {
            0..=15 => {
                let slot = usize::try_from(item.slot).unwrap_or(usize::MAX);
                if slot < p.equip.len() {
                    p.equip[slot] = resumo;
                }
            }
            16..=78 => {
                let slot = usize::try_from(item.slot - 16).unwrap_or(usize::MAX);
                if slot < 63 {
                    p.carry[slot] = resumo;
                }
            }
            79 => p.carry[63] = resumo,
            _ => {}
        }
    }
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

pub(crate) fn servidor(repo: Arc<RepoPersonagem>) -> String {
    let sessoes = SessoesDoCanal::nova(
        repo as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    subir_com(contas_de_teste(), Some(Arc::new(sessoes)))
}

pub(crate) fn frame<T: WirePayload>(payload: &T) -> Vec<u8> {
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

pub(crate) fn campo_nome(nome: &str) -> [u8; 16] {
    let mut campo = [0u8; 16];
    campo[..nome.len()].copy_from_slice(nome.as_bytes());
    campo
}
