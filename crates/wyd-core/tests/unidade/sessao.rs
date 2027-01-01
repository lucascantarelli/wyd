//! Contrato C4 de sessão/personagem (`LCORE-04`): `CoreRepository`, `UnitOfWork`,
//! snapshots, erros tipados e casos de uso com dublê em memória.
//!
//! O dublê aplica as operações em uma cópia do estado e restaura a cópia quando
//! qualquer operação falha; assim a atomicidade e o mapeamento de invariantes
//! são provados sem banco. Nenhum teste usa SQL, driver ou relógio real.

use std::cell::RefCell;
use std::collections::BTreeMap;

use wyd_core::aplicacao::comercio::salvar_comercio_personagem;
use wyd_core::aplicacao::recompensa::salvar_recompensa_personagem;
use wyd_core::aplicacao::sessao::{
    abrir_sessao, abrir_sessao_com_troca, liberar_sessao, salvar_posicao_e_cidade,
    salvar_posicao_personagem, selecionar_personagem,
};
use wyd_core::aplicacao::vida::{salvar_hp_personagem, salvar_mp_personagem};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::recompensa::{CarryItemChange, CharacterRewardSave};
use wyd_core::modelo::sessao::{
    CharacterSnapshot, CharacterTradeSave, CommitReceipt, Operacao, ReleaseReason, SessionSnapshot,
    UnitOfWork,
};
use wyd_core::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};

#[derive(Clone, Default)]
struct Estado {
    sessoes: BTreeMap<SessionId, SessionSnapshot>,
    personagens: BTreeMap<(CharacterId, AccountId), CharacterSnapshot>,
    posicoes: BTreeMap<CharacterId, Ponto>,
    handoffs: BTreeMap<[u8; 32], (i16, i16, i64)>,
    proxima_sessao: u64,
}

#[derive(Default)]
struct Registro {
    sessoes_lidas: Vec<SessionId>,
    personagens_lidos: Vec<(CharacterId, AccountId)>,
    commits: Vec<Vec<Operacao>>,
}

struct RepositorioFalso {
    estado: Estado,
    registro: RefCell<Registro>,
    erro_commit: Option<StoreError>,
    erro_leitura: Option<StoreError>,
}

impl RepositorioFalso {
    fn novo() -> Self {
        let estado = Estado {
            proxima_sessao: 100,
            ..Estado::default()
        };
        Self {
            estado,
            registro: RefCell::new(Registro::default()),
            erro_commit: None,
            erro_leitura: None,
        }
    }

    fn semear_sessao(&mut self, sessao: SessionSnapshot) {
        self.estado.sessoes.insert(sessao.session_id, sessao);
    }

    fn semear_personagem(&mut self, personagem: CharacterSnapshot) {
        self.estado
            .personagens
            .insert((personagem.character_id, personagem.account_id), personagem);
    }

    fn commits(&self) -> Vec<Vec<Operacao>> {
        self.registro.borrow().commits.clone()
    }

    fn leituras_de_sessao(&self) -> Vec<SessionId> {
        self.registro.borrow().sessoes_lidas.clone()
    }

    fn leituras_de_personagem(&self) -> Vec<(CharacterId, AccountId)> {
        self.registro.borrow().personagens_lidos.clone()
    }

    fn sessao(&self, id: SessionId) -> Option<&SessionSnapshot> {
        self.estado.sessoes.get(&id)
    }

    fn posicao(&self, id: CharacterId) -> Option<Ponto> {
        self.estado.posicoes.get(&id).copied()
    }

    fn recibo(sessao: &SessionSnapshot) -> CommitReceipt {
        CommitReceipt::from(sessao.clone())
    }

    fn abrir_sessao(
        &mut self,
        account_id: AccountId,
        group_id: i16,
        channel: i16,
        client_version: i32,
    ) -> Result<CommitReceipt, StoreError> {
        let ja_viva = self
            .estado
            .sessoes
            .values()
            .any(|sessao| sessao.account_id == account_id && sessao.esta_viva());
        if ja_viva {
            return Err(StoreError::InvariantViolation(
                InvariantViolation::AlreadyLive,
            ));
        }
        self.estado.proxima_sessao += 1;
        let id = SessionId::novo(self.estado.proxima_sessao);
        let sessao = SessionSnapshot {
            session_id: id,
            account_id,
            character_id: None,
            group_id,
            channel,
            client_version,
            opened_at_ms: 1_000,
            released_at_ms: None,
            released_reason: None,
        };
        self.estado.sessoes.insert(id, sessao.clone());
        Ok(Self::recibo(&sessao))
    }

    fn aplicar(&mut self, operacao: &Operacao) -> Result<CommitReceipt, StoreError> {
        match operacao {
            Operacao::OpenSession {
                account_id,
                group_id,
                channel,
                client_version,
            } => self.abrir_sessao(*account_id, *group_id, *channel, *client_version),
            Operacao::OpenSessionWithHandoff {
                account_id,
                group_id,
                channel,
                client_version,
                digest,
                expires_at,
            } => {
                if self.estado.handoffs.contains_key(digest) {
                    return Err(StoreError::InvariantViolation(
                        InvariantViolation::HandoffAlreadyConsumed,
                    ));
                }
                self.estado
                    .handoffs
                    .insert(*digest, (*group_id, *channel, *expires_at));
                self.abrir_sessao(*account_id, *group_id, *channel, *client_version)
            }
            Operacao::SelectCharacter {
                session_id,
                account_id,
                character_id,
            } => {
                let sessao = self
                    .estado
                    .sessoes
                    .get(session_id)
                    .cloned()
                    .ok_or(StoreError::NotFound)?;
                if sessao.account_id != *account_id {
                    return Err(StoreError::InvariantViolation(
                        InvariantViolation::SessionAccountMismatch,
                    ));
                }
                if !sessao.esta_viva() || sessao.character_id.is_some() {
                    return Err(StoreError::VersionConflict);
                }
                let personagem = self
                    .estado
                    .personagens
                    .get(&(*character_id, *account_id))
                    .ok_or(StoreError::InvariantViolation(
                        InvariantViolation::CharacterNotAvailable,
                    ))?;
                if personagem.deleted_at_ms.is_some() {
                    return Err(StoreError::InvariantViolation(
                        InvariantViolation::CharacterDeleted,
                    ));
                }
                let outra_viva =
                    self.estado.sessoes.values().any(|outra| {
                        outra.esta_viva() && outra.character_id == Some(*character_id)
                    });
                if outra_viva {
                    return Err(StoreError::InvariantViolation(
                        InvariantViolation::AlreadyLive,
                    ));
                }
                let mut atualizada = sessao;
                atualizada.character_id = Some(*character_id);
                self.estado.sessoes.insert(*session_id, atualizada.clone());
                Ok(Self::recibo(&atualizada))
            }
            Operacao::ReleaseSession { session_id, reason } => {
                let sessao = self
                    .estado
                    .sessoes
                    .get(session_id)
                    .cloned()
                    .ok_or(StoreError::NotFound)?;
                if sessao.released_at_ms.is_some() {
                    if sessao.released_reason == Some(*reason) {
                        return Ok(Self::recibo(&sessao));
                    }
                    return Err(StoreError::VersionConflict);
                }
                let mut atualizada = sessao;
                atualizada.released_at_ms = Some(2_000);
                atualizada.released_reason = Some(*reason);
                self.estado.sessoes.insert(*session_id, atualizada.clone());
                Ok(Self::recibo(&atualizada))
            }
            Operacao::SaveCharacterPosition {
                session_id,
                account_id,
                character_id,
                posicao,
                last_city: _,
            } => {
                let sessao = self
                    .estado
                    .sessoes
                    .get(session_id)
                    .cloned()
                    .ok_or(StoreError::NotFound)?;
                if sessao.account_id != *account_id {
                    return Err(StoreError::InvariantViolation(
                        InvariantViolation::SessionAccountMismatch,
                    ));
                }
                if !sessao.esta_viva() || sessao.character_id != Some(*character_id) {
                    return Err(StoreError::VersionConflict);
                }
                let personagem = self
                    .estado
                    .personagens
                    .get(&(*character_id, *account_id))
                    .ok_or(StoreError::InvariantViolation(
                        InvariantViolation::CharacterNotAvailable,
                    ))?;
                if personagem.deleted_at_ms.is_some() {
                    return Err(StoreError::InvariantViolation(
                        InvariantViolation::CharacterDeleted,
                    ));
                }
                self.estado.posicoes.insert(*character_id, *posicao);
                Ok(Self::recibo(&sessao))
            }
            Operacao::SaveCharacterTrade {
                session_id,
                account_id,
                character_id,
                trade: _,
            } => {
                let sessao = self
                    .estado
                    .sessoes
                    .get(session_id)
                    .cloned()
                    .ok_or(StoreError::NotFound)?;
                if sessao.account_id != *account_id {
                    return Err(StoreError::InvariantViolation(
                        InvariantViolation::SessionAccountMismatch,
                    ));
                }
                if !sessao.esta_viva() || sessao.character_id != Some(*character_id) {
                    return Err(StoreError::VersionConflict);
                }
                Ok(Self::recibo(&sessao))
            }
            Operacao::SaveCargoCoin {
                session_id,
                account_id,
                character_id,
                save: _,
            }
            | Operacao::SaveCargoItem {
                session_id,
                account_id,
                character_id,
                mov: _,
            }
            | Operacao::SaveCharacterQuest {
                session_id,
                account_id,
                character_id,
                save: _,
            }
            | Operacao::SaveCharacterReward {
                session_id,
                account_id,
                character_id,
                save: _,
            }
            | Operacao::SaveCharacterHp {
                session_id,
                account_id,
                character_id,
                hp: _,
            }
            | Operacao::SaveCharacterMp {
                session_id,
                account_id,
                character_id,
                mp: _,
            } => {
                let sessao = self
                    .estado
                    .sessoes
                    .get(session_id)
                    .cloned()
                    .ok_or(StoreError::NotFound)?;
                if sessao.account_id != *account_id {
                    return Err(StoreError::InvariantViolation(
                        InvariantViolation::SessionAccountMismatch,
                    ));
                }
                if !sessao.esta_viva() || sessao.character_id != Some(*character_id) {
                    return Err(StoreError::VersionConflict);
                }
                Ok(Self::recibo(&sessao))
            }
        }
    }
}

impl CoreRepository for RepositorioFalso {
    fn load_session(&self, session_id: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        if let Some(erro) = self.erro_leitura.clone() {
            return Err(erro);
        }
        self.registro.borrow_mut().sessoes_lidas.push(session_id);
        Ok(self.estado.sessoes.get(&session_id).cloned())
    }

    fn load_character(
        &self,
        character_id: CharacterId,
        account_id: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        if let Some(erro) = self.erro_leitura.clone() {
            return Err(erro);
        }
        self.registro
            .borrow_mut()
            .personagens_lidos
            .push((character_id, account_id));
        Ok(self
            .estado
            .personagens
            .get(&(character_id, account_id))
            .cloned())
    }

    fn commit(&mut self, unidade: UnitOfWork) -> Result<CommitReceipt, StoreError> {
        let operacoes = unidade.operacoes().to_vec();
        self.registro.borrow_mut().commits.push(operacoes.clone());
        if let Some(erro) = self.erro_commit.clone() {
            return Err(erro);
        }
        let backup = self.estado.clone();
        let mut recibo = None;
        for operacao in &operacoes {
            match self.aplicar(operacao) {
                Ok(parcial) => recibo = Some(parcial),
                Err(erro) => {
                    self.estado = backup;
                    return Err(erro);
                }
            }
        }
        recibo.ok_or(StoreError::InvariantViolation(InvariantViolation::Other))
    }
}

fn sessao_viva(id: u64, account: u64) -> SessionSnapshot {
    SessionSnapshot {
        session_id: SessionId::novo(id),
        account_id: AccountId::novo(account),
        character_id: None,
        group_id: 1,
        channel: 1,
        client_version: 7662,
        opened_at_ms: 100,
        released_at_ms: None,
        released_reason: None,
    }
}

fn personagem(id: u64, account: u64) -> CharacterSnapshot {
    CharacterSnapshot {
        character_id: CharacterId::novo(id),
        account_id: AccountId::novo(account),
        deleted_at_ms: None,
        content_version: 1,
    }
}

#[test]
fn ausencia_de_sessao_e_personagem_e_none_nunca_erro() {
    let repo = RepositorioFalso::novo();

    assert_eq!(repo.load_session(SessionId::novo(1)), Ok(None));
    assert_eq!(
        repo.load_character(CharacterId::novo(2), AccountId::novo(3)),
        Ok(None)
    );
}

#[test]
fn commit_recebe_operacoes_na_ordem_e_grava_as_duas() {
    let mut repo = RepositorioFalso::novo();
    let primeira = Operacao::OpenSession {
        account_id: AccountId::novo(1),
        group_id: 1,
        channel: 1,
        client_version: 2,
    };
    let segunda = Operacao::OpenSession {
        account_id: AccountId::novo(2),
        group_id: 1,
        channel: 2,
        client_version: 2,
    };
    let unidade = UnitOfWork::nova(primeira.clone()).acrescentar(segunda.clone());

    let recibo = repo.commit(unidade).unwrap();
    let commits = repo.commits();

    assert_eq!(commits.len(), 1);
    assert_eq!(commits[0], vec![primeira, segunda]);
    assert_eq!(
        repo.sessao(SessionId::novo(101))
            .map(|sessao| sessao.account_id),
        Some(AccountId::novo(1))
    );
    assert_eq!(
        repo.sessao(SessionId::novo(102))
            .map(|sessao| sessao.account_id),
        Some(AccountId::novo(2))
    );
    assert_eq!(recibo.session_id, SessionId::novo(102));
    assert_eq!(recibo.estado_final.account_id, AccountId::novo(2));
}

#[test]
fn unidade_de_trabalho_falha_sem_gravar_nenhuma_operacao() {
    let mut repo = RepositorioFalso::novo();
    repo.semear_sessao(sessao_viva(1, 2));
    let primeira = Operacao::OpenSession {
        account_id: AccountId::novo(1),
        group_id: 1,
        channel: 1,
        client_version: 2,
    };
    let segunda = Operacao::OpenSession {
        account_id: AccountId::novo(2),
        group_id: 1,
        channel: 2,
        client_version: 2,
    };
    let unidade = UnitOfWork::nova(primeira).acrescentar(segunda);

    let erro = repo.commit(unidade).unwrap_err();

    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::AlreadyLive)
    );
    assert_eq!(repo.sessao(SessionId::novo(101)), None);
    assert_eq!(repo.commits().len(), 1);
}

#[test]
fn pre_condicao_do_core_rejeita_sem_chamar_commit() {
    let mut repo = RepositorioFalso::novo();
    let mut ocupada = sessao_viva(1, 10);
    ocupada.character_id = Some(CharacterId::novo(7));
    repo.semear_sessao(ocupada);
    repo.semear_personagem(personagem(8, 10));

    let erro = selecionar_personagem(
        &mut repo,
        SessionId::novo(1),
        AccountId::novo(10),
        CharacterId::novo(8),
    )
    .unwrap_err();
    assert_eq!(erro, StoreError::VersionConflict);

    let erro = selecionar_personagem(
        &mut repo,
        SessionId::novo(99),
        AccountId::novo(10),
        CharacterId::novo(8),
    )
    .unwrap_err();
    assert_eq!(erro, StoreError::NotFound);

    let mut repo = RepositorioFalso::novo();
    repo.semear_sessao(sessao_viva(2, 20));
    let mut excluido = personagem(3, 20);
    excluido.deleted_at_ms = Some(55);
    repo.semear_personagem(excluido);

    let erro = selecionar_personagem(
        &mut repo,
        SessionId::novo(2),
        AccountId::novo(20),
        CharacterId::novo(3),
    )
    .unwrap_err();
    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::CharacterDeleted)
    );
    let erro = selecionar_personagem(
        &mut repo,
        SessionId::novo(2),
        AccountId::novo(20),
        CharacterId::novo(4),
    )
    .unwrap_err();
    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::CharacterNotAvailable)
    );

    let mut repo = RepositorioFalso::novo();
    repo.semear_sessao(sessao_viva(3, 30));
    repo.estado.personagens.insert(
        (CharacterId::novo(5), AccountId::novo(30)),
        personagem(5, 31),
    );
    let erro = selecionar_personagem(
        &mut repo,
        SessionId::novo(3),
        AccountId::novo(30),
        CharacterId::novo(5),
    )
    .unwrap_err();
    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::CharacterOtherAccount)
    );
    assert!(repo.commits().is_empty());
}

#[test]
fn selecao_e_liberacao_gravam_a_operacao_e_devolvem_o_estado_final() {
    let mut repo = RepositorioFalso::novo();
    repo.semear_sessao(sessao_viva(5, 50));
    repo.semear_personagem(personagem(6, 50));

    let recibo = selecionar_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
    )
    .unwrap();
    assert_eq!(recibo.character_id, Some(CharacterId::novo(6)));
    assert_eq!(
        repo.commits()[0],
        vec![Operacao::SelectCharacter {
            session_id: SessionId::novo(5),
            account_id: AccountId::novo(50),
            character_id: CharacterId::novo(6),
        }]
    );

    let recibo = liberar_sessao(&mut repo, SessionId::novo(5), ReleaseReason::Disconnect).unwrap();
    assert_eq!(recibo.released_at_ms, Some(2_000));
    assert_eq!(
        recibo.estado_final.released_reason,
        Some(ReleaseReason::Disconnect)
    );
    assert_eq!(
        repo.commits()[1],
        vec![Operacao::ReleaseSession {
            session_id: SessionId::novo(5),
            reason: ReleaseReason::Disconnect,
        }]
    );
}

#[test]
fn commit_incerto_exige_nova_leitura_e_nao_reenvia_unidade() {
    let mut repo = RepositorioFalso::novo();
    repo.semear_sessao(sessao_viva(5, 50));
    repo.semear_personagem(personagem(6, 50));
    repo.erro_commit = Some(StoreError::CommitUncertain);

    let erro = selecionar_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
    )
    .unwrap_err();

    assert_eq!(erro, StoreError::CommitUncertain);
    assert_eq!(repo.commits().len(), 1);
    assert_eq!(
        repo.commits()[0],
        vec![Operacao::SelectCharacter {
            session_id: SessionId::novo(5),
            account_id: AccountId::novo(50),
            character_id: CharacterId::novo(6),
        }]
    );
    assert_eq!(
        repo.leituras_de_sessao(),
        vec![SessionId::novo(5), SessionId::novo(5)]
    );
    assert_eq!(
        repo.leituras_de_personagem(),
        vec![(CharacterId::novo(6), AccountId::novo(50)); 2]
    );
    assert_eq!(repo.sessao(SessionId::novo(5)).unwrap().character_id, None);

    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(8, 80);
    selecionada.character_id = Some(CharacterId::novo(9));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(9, 80));
    repo.erro_commit = Some(StoreError::CommitUncertain);

    let erro = salvar_posicao_personagem(
        &mut repo,
        SessionId::novo(8),
        CharacterId::novo(9),
        Ponto::novo(1, 2),
    )
    .unwrap_err();
    assert_eq!(erro, StoreError::CommitUncertain);
    assert_eq!(repo.commits().len(), 1);
    assert_eq!(
        repo.leituras_de_sessao(),
        vec![SessionId::novo(8), SessionId::novo(8)]
    );
    assert_eq!(
        repo.leituras_de_personagem(),
        vec![(CharacterId::novo(9), AccountId::novo(80))]
    );
}

#[test]
fn liberacao_repetida_do_mesmo_motivo_e_idempotente() {
    let mut repo = RepositorioFalso::novo();
    let mut liberada = sessao_viva(7, 70);
    liberada.released_at_ms = Some(500);
    liberada.released_reason = Some(ReleaseReason::Disconnect);
    repo.semear_sessao(liberada);

    let recibo = liberar_sessao(&mut repo, SessionId::novo(7), ReleaseReason::Disconnect).unwrap();
    assert_eq!(recibo.released_at_ms, Some(500));
    assert_eq!(
        recibo.estado_final.released_reason,
        Some(ReleaseReason::Disconnect)
    );
    assert!(repo.commits().is_empty());

    let erro = liberar_sessao(&mut repo, SessionId::novo(7), ReleaseReason::Admin).unwrap_err();
    assert_eq!(erro, StoreError::VersionConflict);
    assert!(repo.commits().is_empty());
}

#[test]
fn abertura_duplicada_de_conta_vira_already_live() {
    let mut repo = RepositorioFalso::novo();
    repo.semear_sessao(sessao_viva(1, 80));

    let erro = abrir_sessao(&mut repo, AccountId::novo(80), 1, 1, 7662).unwrap_err();

    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::AlreadyLive)
    );
    assert_eq!(repo.commits().len(), 1);
}

#[test]
fn salvar_posicao_grava_apos_selecao_e_devolve_sessao() {
    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(5, 50);
    selecionada.character_id = Some(CharacterId::novo(6));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(6, 50));

    let recibo = salvar_posicao_personagem(
        &mut repo,
        SessionId::novo(5),
        CharacterId::novo(6),
        Ponto::novo(120, 340),
    )
    .unwrap();

    assert_eq!(recibo.session_id, SessionId::novo(5));
    assert_eq!(recibo.character_id, Some(CharacterId::novo(6)));
    assert_eq!(
        repo.posicao(CharacterId::novo(6)),
        Some(Ponto::novo(120, 340))
    );
    assert_eq!(
        repo.commits()[0],
        vec![Operacao::SaveCharacterPosition {
            session_id: SessionId::novo(5),
            account_id: AccountId::novo(50),
            character_id: CharacterId::novo(6),
            posicao: Ponto::novo(120, 340),
            last_city: None,
        }]
    );

    for posicao in [
        Ponto::novo(-1, 0),
        Ponto::novo(0, -1),
        Ponto::novo(32_768, 0),
    ] {
        let erro =
            salvar_posicao_personagem(&mut repo, SessionId::novo(5), CharacterId::novo(6), posicao)
                .unwrap_err();
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::InvalidPosition)
        );
    }
    assert_eq!(repo.commits().len(), 1);
    assert_eq!(
        repo.posicao(CharacterId::novo(6)),
        Some(Ponto::novo(120, 340))
    );
}

#[test]
fn salvar_hp_grava_apos_selecao_e_recusa_hp_negativo() {
    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(5, 50);
    selecionada.character_id = Some(CharacterId::novo(6));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(6, 50));

    let recibo =
        salvar_hp_personagem(&mut repo, SessionId::novo(5), CharacterId::novo(6), 17).unwrap();
    assert_eq!(recibo.character_id, Some(CharacterId::novo(6)));
    assert_eq!(
        repo.commits()[0],
        vec![Operacao::SaveCharacterHp {
            session_id: SessionId::novo(5),
            account_id: AccountId::novo(50),
            character_id: CharacterId::novo(6),
            hp: 17,
        }]
    );

    let erro =
        salvar_hp_personagem(&mut repo, SessionId::novo(5), CharacterId::novo(6), -1).unwrap_err();
    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::Other)
    );

    let recibo =
        salvar_mp_personagem(&mut repo, SessionId::novo(5), CharacterId::novo(6), 42).unwrap();
    assert_eq!(recibo.character_id, Some(CharacterId::novo(6)));
    assert_eq!(
        repo.commits()[1],
        vec![Operacao::SaveCharacterMp {
            session_id: SessionId::novo(5),
            account_id: AccountId::novo(50),
            character_id: CharacterId::novo(6),
            mp: 42,
        }]
    );
    let erro =
        salvar_mp_personagem(&mut repo, SessionId::novo(5), CharacterId::novo(6), -1).unwrap_err();
    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::Other)
    );
    assert_eq!(repo.commits().len(), 2);
}

#[test]
fn salvar_posicao_e_cidade_grava_cidade_valida_e_recusa_invalida() {
    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(5, 50);
    selecionada.character_id = Some(CharacterId::novo(6));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(6, 50));

    let recibo = salvar_posicao_e_cidade(
        &mut repo,
        SessionId::novo(5),
        CharacterId::novo(6),
        Ponto::novo(2086, 2093),
        Some(0),
    )
    .expect("cidade válida");
    assert_eq!(recibo.character_id, Some(CharacterId::novo(6)));
    assert_eq!(
        repo.commits()[0],
        vec![Operacao::SaveCharacterPosition {
            session_id: SessionId::novo(5),
            account_id: AccountId::novo(50),
            character_id: CharacterId::novo(6),
            posicao: Ponto::novo(2086, 2093),
            last_city: Some(0),
        }]
    );

    let erro = salvar_posicao_e_cidade(
        &mut repo,
        SessionId::novo(5),
        CharacterId::novo(6),
        Ponto::novo(1, 2),
        Some(5),
    )
    .unwrap_err();
    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::InvalidLastCity)
    );
    assert_eq!(repo.commits().len(), 1);
}

#[test]
fn salvar_posicao_recusa_sessao_sem_personagem_sem_commit() {
    let mut repo = RepositorioFalso::novo();
    repo.semear_sessao(sessao_viva(5, 50));
    repo.semear_personagem(personagem(6, 50));

    let erro = salvar_posicao_personagem(
        &mut repo,
        SessionId::novo(5),
        CharacterId::novo(6),
        Ponto::novo(1, 2),
    )
    .unwrap_err();

    assert_eq!(erro, StoreError::VersionConflict);
    assert!(repo.commits().is_empty());
    assert_eq!(repo.posicao(CharacterId::novo(6)), None);
}

#[test]
fn erro_de_leitura_propaga_sem_chamar_commit() {
    let mut repo = RepositorioFalso::novo();
    repo.erro_leitura = Some(StoreError::Unavailable { retryable: true });

    let erro = selecionar_personagem(
        &mut repo,
        SessionId::novo(1),
        AccountId::novo(1),
        CharacterId::novo(1),
    )
    .unwrap_err();

    assert_eq!(erro, StoreError::Unavailable { retryable: true });
    assert!(repo.commits().is_empty());
}

#[test]
fn abertura_com_handoff_usa_uma_unica_uow_e_consome_digest() {
    let mut repo = RepositorioFalso::novo();
    let digest = [0x77; 32];

    let recibo = abrir_sessao_com_troca(&mut repo, AccountId::novo(1), 2, 3, 7662, digest, 9_999)
        .expect("abre com handoff");

    assert_eq!(repo.commits().len(), 1);
    assert_eq!(
        repo.commits()[0],
        vec![Operacao::OpenSessionWithHandoff {
            account_id: AccountId::novo(1),
            group_id: 2,
            channel: 3,
            client_version: 7662,
            digest,
            expires_at: 9_999,
        }]
    );
    assert_eq!(repo.estado.handoffs.get(&digest), Some(&(2, 3, 9_999)));
    assert_eq!(recibo.estado_final.channel, 3);
    assert_eq!(repo.estado.sessoes.len(), 1);
}

#[test]
fn handoff_ja_consumido_recusa_sem_retry_e_sem_sessao_extra() {
    let mut repo = RepositorioFalso::novo();
    let digest = [0x78; 32];
    let _ = abrir_sessao_com_troca(&mut repo, AccountId::novo(1), 1, 2, 7662, digest, 9_999)
        .expect("primeiro consumo");

    let erro = abrir_sessao_com_troca(&mut repo, AccountId::novo(2), 1, 2, 7662, digest, 9_999)
        .unwrap_err();

    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::HandoffAlreadyConsumed)
    );
    assert_eq!(
        repo.commits().len(),
        2,
        "uma tentativa por chamada, sem retry"
    );
    assert_eq!(repo.estado.sessoes.len(), 1);
    assert!(repo.estado.handoffs.contains_key(&digest));
}

#[test]
fn falha_depois_do_consumo_desfaz_handoff_e_sessao() {
    let mut repo = RepositorioFalso::novo();
    repo.semear_sessao(sessao_viva(9, 90));
    let digest = [0x79; 32];

    let erro = abrir_sessao_com_troca(&mut repo, AccountId::novo(90), 1, 1, 7662, digest, 9_999)
        .unwrap_err();

    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::AlreadyLive)
    );
    assert!(!repo.estado.handoffs.contains_key(&digest));
    assert_eq!(repo.estado.sessoes.len(), 1);
    assert_eq!(repo.commits().len(), 1);
}

#[test]
fn commit_incerto_na_abertura_com_handoff_nao_reenvia_unidade() {
    let mut repo = RepositorioFalso::novo();
    repo.erro_commit = Some(StoreError::CommitUncertain);
    let digest = [0x7a; 32];

    let erro = abrir_sessao_com_troca(&mut repo, AccountId::novo(1), 1, 1, 7662, digest, 9_999)
        .unwrap_err();

    assert_eq!(erro, StoreError::CommitUncertain);
    assert_eq!(repo.commits().len(), 1);
    assert!(!repo.estado.handoffs.contains_key(&digest));
    assert!(repo.estado.sessoes.is_empty());
}

#[test]
fn salvar_comercio_valida_troca_e_grava_uow() {
    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(5, 50);
    selecionada.character_id = Some(CharacterId::novo(6));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(6, 50));
    let item = ItemResumo {
        index: 591,
        qty: 2,
        refine: 4,
        ancient: false,
        gem_effect: 0,
        gem_value: 0,
        flags: 0,
    };
    let compra = CharacterTradeSave {
        coin_expected: 500_000,
        coin_after: 375_000,
        slot: 19,
        expected_item: None,
        after_item: Some(item),
    };
    let recibo = salvar_comercio_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
        compra.clone(),
    )
    .expect("compra válida");
    assert_eq!(recibo.session_id, SessionId::novo(5));
    assert_eq!(
        repo.commits()[0],
        vec![Operacao::SaveCharacterTrade {
            session_id: SessionId::novo(5),
            account_id: AccountId::novo(50),
            character_id: CharacterId::novo(6),
            trade: compra.clone(),
        }]
    );
    let invalidas = [
        CharacterTradeSave {
            coin_expected: -1,
            ..compra.clone()
        },
        CharacterTradeSave {
            coin_after: -1,
            ..compra.clone()
        },
        CharacterTradeSave {
            slot: 80,
            ..compra.clone()
        },
        CharacterTradeSave {
            expected_item: None,
            after_item: None,
            ..compra.clone()
        },
        CharacterTradeSave {
            expected_item: Some(item),
            after_item: Some(item),
            ..compra.clone()
        },
        CharacterTradeSave {
            after_item: Some(ItemResumo { refine: 16, ..item }),
            ..compra.clone()
        },
        CharacterTradeSave {
            after_item: Some(ItemResumo {
                gem_effect: 1,
                gem_value: 0,
                ..item
            }),
            ..compra.clone()
        },
        CharacterTradeSave {
            after_item: Some(ItemResumo {
                gem_effect: 1,
                gem_value: 5,
                refine: 0,
                ..item
            }),
            ..compra.clone()
        },
    ];
    for trade in invalidas {
        let erro = salvar_comercio_personagem(
            &mut repo,
            SessionId::novo(5),
            AccountId::novo(50),
            CharacterId::novo(6),
            trade,
        )
        .expect_err("troca malformada");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::Other)
        );
    }
    assert_eq!(repo.commits().len(), 1, "recusas não chamam commit");
    let mut sem_personagem = sessao_viva(7, 70);
    sem_personagem.character_id = None;
    repo.semear_sessao(sem_personagem);
    let erro = salvar_comercio_personagem(
        &mut repo,
        SessionId::novo(7),
        AccountId::novo(70),
        CharacterId::novo(6),
        compra,
    )
    .expect_err("sessão sem personagem");
    assert_eq!(erro, StoreError::VersionConflict);
    assert_eq!(repo.commits().len(), 1);
}

#[test]
fn salvar_recompensa_valida_cas_e_recusa_save_vazio_ou_invalido() {
    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(5, 50);
    selecionada.character_id = Some(CharacterId::novo(6));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(6, 50));
    let item = ItemResumo {
        index: 591,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let save = CharacterRewardSave {
        exp_expected: 0,
        exp_after: 4_250,
        level_expected: 1,
        level_after: 6,
        coin_expected: 100,
        coin_after: 150,
        items: vec![CarryItemChange {
            slot: 0,
            expected_item: None,
            after_item: Some(item),
        }],
        equip: Some(wyd_core::modelo::recompensa::EquipItemChange {
            slot: 13,
            expected_item: None,
            after_item: Some(ItemResumo {
                index: 753,
                refine: 1,
                ..item
            }),
        }),
        chaos: None,
        bonus_de_nivel: None,
    };
    let recibo = salvar_recompensa_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
        save.clone(),
    )
    .expect("recompensa válida");
    assert_eq!(recibo.session_id, SessionId::novo(5));
    assert_eq!(
        repo.commits()[0],
        vec![Operacao::SaveCharacterReward {
            session_id: SessionId::novo(5),
            account_id: AccountId::novo(50),
            character_id: CharacterId::novo(6),
            save: save.clone(),
        }]
    );
    let vazia = CharacterRewardSave {
        exp_expected: 10,
        exp_after: 10,
        level_expected: 1,
        level_after: 1,
        coin_expected: 10,
        coin_after: 10,
        items: Vec::new(),
        equip: None,
        chaos: None,
        bonus_de_nivel: None,
    };
    for invalida in [
        vazia,
        CharacterRewardSave {
            items: vec![CarryItemChange {
                slot: 64,
                expected_item: None,
                after_item: Some(item),
            }],
            ..save.clone()
        },
        CharacterRewardSave {
            items: vec![CarryItemChange {
                slot: 0,
                expected_item: None,
                after_item: Some(ItemResumo { index: 0, ..item }),
            }],
            ..save.clone()
        },
        CharacterRewardSave {
            equip: Some(wyd_core::modelo::recompensa::EquipItemChange {
                slot: 16,
                expected_item: None,
                after_item: Some(item),
            }),
            ..save.clone()
        },
        CharacterRewardSave {
            equip: Some(wyd_core::modelo::recompensa::EquipItemChange {
                slot: 13,
                expected_item: None,
                after_item: None,
            }),
            ..save.clone()
        },
        CharacterRewardSave {
            bonus_de_nivel: Some(wyd_core::modelo::recompensa::BonusDeNivel {
                score_bonus_expected: 10,
                score_bonus_after: 5,
                special_bonus_expected: 0,
                special_bonus_after: 0,
                skill_bonus_expected: 0,
                skill_bonus_after: 0,
                base_ac_expected: 0,
                base_ac_after: 0,
                current_ac_expected: 0,
                current_ac_after: 0,
            }),
            ..save.clone()
        },
        CharacterRewardSave {
            level_after: 1,
            bonus_de_nivel: Some(wyd_core::modelo::recompensa::BonusDeNivel {
                score_bonus_expected: 0,
                score_bonus_after: 0,
                special_bonus_expected: 0,
                special_bonus_after: 0,
                skill_bonus_expected: 0,
                skill_bonus_after: 0,
                base_ac_expected: 0,
                base_ac_after: 0,
                current_ac_expected: 0,
                current_ac_after: 0,
            }),
            ..save.clone()
        },
    ] {
        let erro = salvar_recompensa_personagem(
            &mut repo,
            SessionId::novo(5),
            AccountId::novo(50),
            CharacterId::novo(6),
            invalida,
        )
        .expect_err("recompensa malformada");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::Other)
        );
    }
    assert_eq!(repo.commits().len(), 1, "recusas não chamam commit");
}

#[test]
fn salvar_recompensa_aceita_somente_item_de_equipamento() {
    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(5, 50);
    selecionada.character_id = Some(CharacterId::novo(6));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(6, 50));
    let antes = ItemResumo {
        index: 1726,
        qty: 1,
        refine: 1,
        ..ItemResumo::VAZIO
    };
    let save = CharacterRewardSave {
        exp_expected: 4_250,
        exp_after: 4_250,
        level_expected: 12,
        level_after: 12,
        coin_expected: 900,
        coin_after: 900,
        items: Vec::new(),
        equip: Some(wyd_core::modelo::recompensa::EquipItemChange {
            slot: 13,
            expected_item: Some(antes),
            after_item: None,
        }),
        chaos: None,
        bonus_de_nivel: None,
    };
    salvar_recompensa_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
        save,
    )
    .expect("mudança só de equipamento é válida");
    assert_eq!(repo.commits().len(), 1);
}

#[test]
fn salvar_recompensa_aceita_somente_chaos_e_recusa_chaos_fora_da_faixa() {
    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(5, 50);
    selecionada.character_id = Some(CharacterId::novo(6));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(6, 50));
    let chaos = wyd_core::modelo::recompensa::ChaosSave {
        cp_expected: 0,
        cp_after: -2,
        cur_kill_expected: 0,
        cur_kill_after: 1,
        tot_kill_expected: 0,
        tot_kill_after: 1,
    };
    let save = CharacterRewardSave {
        exp_expected: 0,
        exp_after: 0,
        level_expected: 1,
        level_after: 1,
        coin_expected: 100,
        coin_after: 100,
        items: Vec::new(),
        equip: None,
        chaos: Some(chaos),
        bonus_de_nivel: None,
    };
    salvar_recompensa_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
        save.clone(),
    )
    .expect("mudança só de chaos é válida");
    let invalido = CharacterRewardSave {
        chaos: Some(wyd_core::modelo::recompensa::ChaosSave {
            cur_kill_after: 201,
            ..chaos
        }),
        ..save
    };
    let erro = salvar_recompensa_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
        invalido,
    )
    .expect_err("CurKill acima de 200 é malformado");
    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::Other)
    );
    assert_eq!(repo.commits().len(), 1, "recusa não chama commit");
}

#[test]
fn salvar_recompensa_aceita_penalidade_de_exp_e_item_sem_cair_de_nivel() {
    let mut repo = RepositorioFalso::novo();
    let mut selecionada = sessao_viva(5, 50);
    selecionada.character_id = Some(CharacterId::novo(6));
    repo.semear_sessao(selecionada);
    repo.semear_personagem(personagem(6, 50));
    let item = ItemResumo {
        index: 591,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let save = CharacterRewardSave {
        exp_expected: 4_250,
        exp_after: 3_825,
        level_expected: 12,
        level_after: 12,
        coin_expected: 900,
        coin_after: 900,
        items: vec![CarryItemChange {
            slot: 0,
            expected_item: Some(item),
            after_item: None,
        }],
        equip: None,
        chaos: None,
        bonus_de_nivel: None,
    };
    let recibo = salvar_recompensa_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
        save,
    )
    .expect("penalidade válida");
    assert_eq!(recibo.character_id, Some(CharacterId::novo(6)));
    let nivel_alterado = CharacterRewardSave {
        exp_expected: 4_250,
        exp_after: 3_825,
        level_expected: 12,
        level_after: 11,
        coin_expected: 900,
        coin_after: 900,
        items: Vec::new(),
        equip: None,
        chaos: None,
        bonus_de_nivel: None,
    };
    let erro = salvar_recompensa_personagem(
        &mut repo,
        SessionId::novo(5),
        AccountId::novo(50),
        CharacterId::novo(6),
        nivel_alterado,
    )
    .expect_err("perda de EXP não pode mudar o nível");
    assert_eq!(
        erro,
        StoreError::InvariantViolation(InvariantViolation::Other)
    );
    assert_eq!(repo.commits().len(), 1, "recusa não chama commit");
}
