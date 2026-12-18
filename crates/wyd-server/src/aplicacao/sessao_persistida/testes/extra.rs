//! Dublê de canal e testes de regras de entrada da sessão persistida.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::*;
use crate::dominio::canal_regras::{ConfiguracaoDoCanal, EstadoDoCanal, PapelDoCanal};
use crate::porta::relogio::RelogioDeParede;
use wyd_core::modelo::sessao::SessionSnapshot;

pub(super) struct RelogioFixo(pub(super) AtomicI64);

impl RelogioFixo {
    pub(super) fn novo(agora: i64) -> Arc<Self> {
        Arc::new(Self(AtomicI64::new(agora)))
    }

    pub(super) fn avancar(&self, segundos: i64) {
        self.0.fetch_add(segundos, Ordering::SeqCst);
    }
}

impl RelogioDeParede for RelogioFixo {
    fn agora_segundos(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TokenConsumido {
    pub(super) digest: [u8; 32],
    pub(super) grupo: i16,
    pub(super) canal: i16,
    pub(super) expira_em: i64,
}

pub(super) struct RepoCanal {
    canais: Mutex<HashMap<i16, EstadoDoCanal>>,
    aberturas: Mutex<Vec<(i16, i16)>>,
    tokens: Mutex<Vec<TokenConsumido>>,
    erro_abertura: Mutex<Option<StoreError>>,
    proxima: AtomicU64,
}

impl RepoCanal {
    pub(super) fn novo(canais: impl IntoIterator<Item = (i16, EstadoDoCanal)>) -> Arc<Self> {
        Arc::new(Self {
            canais: Mutex::new(canais.into_iter().collect()),
            aberturas: Mutex::new(Vec::new()),
            tokens: Mutex::new(Vec::new()),
            erro_abertura: Mutex::new(None),
            proxima: AtomicU64::new(1),
        })
    }

    pub(super) fn aberturas(&self) -> Vec<(i16, i16)> {
        self.aberturas
            .lock()
            .map(|lista| lista.clone())
            .unwrap_or_default()
    }

    pub(super) fn tokens(&self) -> Vec<TokenConsumido> {
        self.tokens
            .lock()
            .map(|lista| lista.clone())
            .unwrap_or_default()
    }

    pub(super) fn com_erro_de_abertura(self: &Arc<Self>, erro: StoreError) -> Arc<Self> {
        if let Ok(mut guarda) = self.erro_abertura.lock() {
            *guarda = Some(erro);
        }
        Arc::clone(self)
    }

    pub(super) fn limpar_erro_de_abertura(&self) {
        if let Ok(mut guarda) = self.erro_abertura.lock() {
            *guarda = None;
        }
    }

    fn erro_atual(&self) -> Option<StoreError> {
        self.erro_abertura
            .lock()
            .ok()
            .and_then(|guarda| guarda.clone())
    }

    fn registrar_abertura(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        if let Ok(mut lista) = self.aberturas.lock() {
            lista.push((grupo, canal));
        }
        Ok(SessionSnapshot {
            session_id: SessionId::novo(self.proxima.fetch_add(1, Ordering::SeqCst)),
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
}

pub(super) fn estado(
    papel: PapelDoCanal,
    enabled: bool,
    maintenance: bool,
    max_players: i32,
    sessoes_vivas: u32,
) -> EstadoDoCanal {
    EstadoDoCanal {
        configuracao: ConfiguracaoDoCanal {
            enabled,
            max_players,
            maintenance,
            papel,
        },
        sessoes_vivas,
    }
}

pub(super) fn normal() -> EstadoDoCanal {
    estado(PapelDoCanal::Normal, true, false, 10, 0)
}

pub(super) fn verde() -> EstadoDoCanal {
    estado(PapelDoCanal::Verde, true, false, 10, 0)
}

pub(super) fn canal(numero: i16) -> Canal {
    Canal::novo(1, numero).expect("canal")
}

impl RepositorioSessao for RepoCanal {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok(login
            .trim()
            .eq_ignore_ascii_case("teste01")
            .then_some(AccountId::novo(7)))
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        if let Some(erro) = self.erro_atual() {
            return Err(erro);
        }
        self.registrar_abertura(conta, grupo, canal, versao_cliente)
    }

    fn abrir_sessao_com_troca(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
        digest: [u8; 32],
        expira_em: i64,
    ) -> Result<SessionSnapshot, StoreError> {
        let erro = self.erro_atual();
        if let Some(erro) = &erro {
            if !matches!(erro, StoreError::CommitUncertain) {
                return Err(erro.clone());
            }
        }
        {
            let tokens = self
                .tokens
                .lock()
                .map_err(|_| StoreError::Unavailable { retryable: false })?;
            if tokens.iter().any(|registrado| registrado.digest == digest) {
                return Err(StoreError::InvariantViolation(
                    wyd_core::porta::core_repository::InvariantViolation::HandoffAlreadyConsumed,
                ));
            }
        }
        let sessao = self.registrar_abertura(conta, grupo, canal, versao_cliente)?;
        self.tokens
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?
            .push(TokenConsumido {
                digest,
                grupo,
                canal,
                expira_em,
            });
        if let Some(erro) = erro {
            return Err(erro);
        }
        Ok(sessao)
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

    fn carregar_sessao(&self, _sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(None)
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<wyd_core::modelo::sessao::CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, _conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        Ok(Vec::new())
    }

    fn estado_do_canal(
        &self,
        _grupo: i16,
        canal: i16,
    ) -> Result<Option<EstadoDoCanal>, StoreError> {
        Ok(self
            .canais
            .lock()
            .ok()
            .and_then(|canais| canais.get(&canal).copied()))
    }
}
