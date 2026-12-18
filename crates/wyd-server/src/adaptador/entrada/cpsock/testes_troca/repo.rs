//! Repositório em memória compartilhado pelos dois servidores do teste de troca.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};
use wyd_core::porta::persistencia::FalhaDePersistencia;
use wyd_protocol::PROTOCOL_VERSION;

use super::super::testes_selecao::personagem;
use crate::dominio::canal_regras::{ConfiguracaoDoCanal, EstadoDoCanal, PapelDoCanal};
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioCheckpoint};
use crate::porta::repositorio_sessao::RepositorioSessao;
pub(super) const CHAVE: &str = "chave-de-teste-da-troca";
pub(super) const CONTA: &str = "teste01";
#[derive(Clone)]
pub(super) struct SessaoEstado {
    pub(super) id: SessionId,
    pub(super) conta: AccountId,
    pub(super) grupo: i16,
    pub(super) canal: i16,
    pub(super) personagem: Option<CharacterId>,
    pub(super) motivo: Option<ReleaseReason>,
}
struct Estado {
    canais: HashMap<i16, ConfiguracaoDoCanal>,
    sessoes: Vec<SessaoEstado>,
    tokens: Vec<[u8; 32]>,
    proximo: u64,
}
pub(super) struct RepoCompartilhado {
    estado: Arc<Mutex<Estado>>,
    personagens: Vec<PersonagemResumo>,
}
impl RepoCompartilhado {
    pub(super) fn novo() -> Arc<Self> {
        let mut canais = HashMap::new();
        canais.insert(
            1,
            ConfiguracaoDoCanal {
                enabled: true,
                max_players: 10,
                maintenance: false,
                papel: PapelDoCanal::Normal,
            },
        );
        canais.insert(
            2,
            ConfiguracaoDoCanal {
                enabled: true,
                max_players: 10,
                maintenance: false,
                papel: PapelDoCanal::Verde,
            },
        );
        canais.insert(
            3,
            ConfiguracaoDoCanal {
                enabled: false,
                max_players: 10,
                maintenance: false,
                papel: PapelDoCanal::Normal,
            },
        );
        canais.insert(
            4,
            ConfiguracaoDoCanal {
                enabled: true,
                max_players: 0,
                maintenance: false,
                papel: PapelDoCanal::Normal,
            },
        );
        Arc::new(Self {
            estado: Arc::new(Mutex::new(Estado {
                canais,
                sessoes: Vec::new(),
                tokens: Vec::new(),
                proximo: 1,
            })),
            personagens: vec![personagem(0, "Aprendiz", 31), personagem(3, "Caçadora", 33)],
        })
    }

    fn snapshot(sessao: &SessaoEstado) -> SessionSnapshot {
        SessionSnapshot {
            session_id: sessao.id,
            account_id: sessao.conta,
            character_id: sessao.personagem,
            group_id: sessao.grupo,
            channel: sessao.canal,
            client_version: i32::from(PROTOCOL_VERSION),
            opened_at_ms: 1,
            released_at_ms: sessao.motivo.map(|_| 2),
            released_reason: sessao.motivo,
        }
    }

    pub(super) fn sessoes(&self) -> Vec<SessaoEstado> {
        self.estado
            .lock()
            .map(|estado| estado.sessoes.clone())
            .unwrap_or_default()
    }
}
impl RepositorioSessao for RepoCompartilhado {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok(login
            .trim()
            .eq_ignore_ascii_case(CONTA)
            .then_some(AccountId::novo(7)))
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        _versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        if estado
            .sessoes
            .iter()
            .any(|sessao| sessao.conta == conta && sessao.motivo.is_none())
        {
            return Err(StoreError::InvariantViolation(
                InvariantViolation::AlreadyLive,
            ));
        }
        let Some(config) = estado.canais.get(&canal).copied() else {
            return Err(StoreError::InvariantViolation(
                InvariantViolation::ChannelNotFound,
            ));
        };
        if !config.enabled {
            return Err(StoreError::InvariantViolation(
                InvariantViolation::ChannelDisabled,
            ));
        }
        if config.maintenance {
            return Err(StoreError::InvariantViolation(
                InvariantViolation::ChannelMaintenance,
            ));
        }
        let vivas = estado
            .sessoes
            .iter()
            .filter(|sessao| {
                sessao.grupo == grupo && sessao.canal == canal && sessao.motivo.is_none()
            })
            .count();
        let limite = usize::try_from(config.max_players.unsigned_abs()).unwrap_or(usize::MAX);
        if config.max_players <= 0 || vivas >= limite {
            return Err(StoreError::InvariantViolation(
                InvariantViolation::ChannelFull,
            ));
        }
        let id = SessionId::novo(estado.proximo);
        estado.proximo += 1;
        let sessao = SessaoEstado {
            id,
            conta,
            grupo,
            canal,
            personagem: None,
            motivo: None,
        };
        let snapshot = Self::snapshot(&sessao);
        estado.sessoes.push(sessao);
        Ok(snapshot)
    }

    fn abrir_sessao_com_troca(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
        digest: [u8; 32],
        _expira_em: i64,
    ) -> Result<SessionSnapshot, StoreError> {
        {
            let estado = self
                .estado
                .lock()
                .map_err(|_| StoreError::Unavailable { retryable: false })?;
            if estado.tokens.contains(&digest) {
                return Err(StoreError::InvariantViolation(
                    InvariantViolation::HandoffAlreadyConsumed,
                ));
            }
        }
        let snapshot = self.abrir_sessao(conta, grupo, canal, versao_cliente)?;
        self.estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?
            .tokens
            .push(digest);
        Ok(snapshot)
    }

    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        let Some(item) = estado.sessoes.iter_mut().find(|item| item.id == sessao) else {
            return Err(StoreError::NotFound);
        };
        if item.conta != conta || item.motivo.is_some() || item.personagem.is_some() {
            return Err(StoreError::VersionConflict);
        }
        item.personagem = Some(personagem);
        Ok(())
    }

    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        let Some(item) = estado.sessoes.iter_mut().find(|item| item.id == sessao) else {
            return Err(StoreError::NotFound);
        };
        if item.motivo.is_none() {
            item.motivo = Some(motivo);
        }
        Ok(())
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(self.estado.lock().ok().and_then(|estado| {
            estado
                .sessoes
                .iter()
                .find(|item| item.id == sessao)
                .map(Self::snapshot)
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
        Ok(if conta == AccountId::novo(7) {
            self.personagens.clone()
        } else {
            Vec::new()
        })
    }

    fn estado_do_canal(&self, grupo: i16, canal: i16) -> Result<Option<EstadoDoCanal>, StoreError> {
        let estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        let Some(config) = estado.canais.get(&canal).copied() else {
            return Ok(None);
        };
        let vivas = estado
            .sessoes
            .iter()
            .filter(|sessao| {
                sessao.grupo == grupo && sessao.canal == canal && sessao.motivo.is_none()
            })
            .count();
        Ok(Some(EstadoDoCanal {
            configuracao: config,
            sessoes_vivas: u32::try_from(vivas).unwrap_or(u32::MAX),
        }))
    }
}

pub(super) struct CheckpointOk;

impl CheckpointDeSessao for CheckpointOk {
    fn executar(&self) -> Result<RelatorioCheckpoint, Vec<FalhaDePersistencia>> {
        Ok(RelatorioCheckpoint { gravadas: 1 })
    }
}
