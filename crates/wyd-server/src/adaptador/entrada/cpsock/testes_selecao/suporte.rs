use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

use super::super::testes::{contas_de_teste, subir_com};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::dominio::canal_regras::PapelDoCanal;
use crate::dominio::teleporte::PonteDeTeleporte;
use crate::porta::mundo::PresencaNoMundo;
use crate::porta::repositorio_sessao::RepositorioSessao;

pub(crate) struct RepoSelecao {
    personagens: Vec<PersonagemResumo>,
    pub(crate) selecionados: Mutex<Vec<(u64, u64)>>,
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

pub(crate) fn personagem(slot: i16, nome: &str, id: u64) -> PersonagemResumo {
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
    pub(crate) fn selecionados(&self) -> Vec<(u64, u64)> {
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

pub(crate) fn servidor_com_ponte(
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

pub(crate) fn servidor_com(
    personagens: Vec<PersonagemResumo>,
    presenca: Option<Arc<dyn PresencaNoMundo>>,
    falhar_selecao: bool,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    servidor_com_opcoes(personagens, presenca, falhar_selecao, None)
}

pub(crate) fn servidor_com_papel(
    personagens: Vec<PersonagemResumo>,
    papel: PapelDoCanal,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    servidor_com_opcoes(personagens, None, false, Some(papel))
}

pub(crate) fn servidor(
    personagens: Vec<PersonagemResumo>,
) -> (String, Arc<RepoSelecao>, mpsc::Receiver<String>) {
    servidor_com(personagens, None, false)
}

pub(crate) fn servidor_com_presenca(
    personagens: Vec<PersonagemResumo>,
    presenca: Arc<dyn PresencaNoMundo>,
) -> (String, mpsc::Receiver<String>) {
    let (bind, _repo, rx) = servidor_com(personagens, Some(presenca), false);
    (bind, rx)
}
