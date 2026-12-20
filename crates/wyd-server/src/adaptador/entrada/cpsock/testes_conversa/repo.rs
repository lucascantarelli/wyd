//! Repositório e servidor de teste da conversa de jogo no CPSock.

use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

use super::super::testes::subir_com;
use super::super::CentralDeConversa;
use crate::adaptador::saida::arquivo::contas;
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::dominio::conversa::AtributosDeChat;
use crate::porta::conversa::ConversaNoCanal;
use crate::porta::repositorio_sessao::RepositorioSessao;

struct EstadoConversa {
    proximo: u64,
    sessoes: Vec<SessionSnapshot>,
}

/// Conta, personagem e atributos de roteamento de cada login de teste.
fn dados_da_conta(conta: AccountId) -> Option<(u64, &'static str, i16, i16, AtributosDeChat)> {
    match conta.get() {
        7 => Some((
            33,
            "Caçadora",
            2050,
            2096,
            AtributosDeChat {
                party: Some(1),
                guilda: Some(10),
                staff: false,
            },
        )),
        8 => Some((
            34,
            "Guerreiro",
            2060,
            2096,
            AtributosDeChat {
                party: Some(1),
                guilda: Some(10),
                staff: false,
            },
        )),
        9 => Some((
            35,
            "Mestre",
            2080,
            2096,
            AtributosDeChat {
                party: None,
                guilda: None,
                staff: true,
            },
        )),
        10 => Some((36, "Andarilho", 2150, 2096, AtributosDeChat::padrao())),
        _ => None,
    }
}

/// Repositório em memória com quatro sessões e atributos de chat distintos.
pub(super) struct RepoConversa {
    estado: Mutex<EstadoConversa>,
}

impl RepoConversa {
    pub(super) fn nova() -> Arc<Self> {
        Arc::new(Self {
            estado: Mutex::new(EstadoConversa {
                proximo: 11,
                sessoes: Vec::new(),
            }),
        })
    }

    pub(super) fn sessoes(&self) -> Vec<SessionSnapshot> {
        self.estado
            .lock()
            .map(|estado| estado.sessoes.clone())
            .unwrap_or_default()
    }
}

impl RepositorioSessao for RepoConversa {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        match login.trim().to_ascii_lowercase().as_str() {
            "teste01" => Ok(Some(AccountId::novo(7))),
            "teste02" => Ok(Some(AccountId::novo(8))),
            "teste03" => Ok(Some(AccountId::novo(9))),
            "teste04" => Ok(Some(AccountId::novo(10))),
            _ => Ok(None),
        }
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        let session_id = SessionId::novo(estado.proximo);
        estado.proximo += 1;
        let snapshot = SessionSnapshot {
            session_id,
            account_id: conta,
            character_id: None,
            group_id: grupo,
            channel: canal,
            client_version: versao_cliente,
            opened_at_ms: 1,
            released_at_ms: None,
            released_reason: None,
        };
        estado.sessoes.push(snapshot.clone());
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
        let Some(item) = estado
            .sessoes
            .iter_mut()
            .find(|item| item.session_id == sessao)
        else {
            return Err(StoreError::NotFound);
        };
        if item.account_id != conta || item.released_at_ms.is_some() || item.character_id.is_some()
        {
            return Err(StoreError::VersionConflict);
        }
        item.character_id = Some(personagem);
        Ok(())
    }

    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        let mut estado = self
            .estado
            .lock()
            .map_err(|_| StoreError::Unavailable { retryable: false })?;
        let Some(item) = estado
            .sessoes
            .iter_mut()
            .find(|item| item.session_id == sessao)
        else {
            return Err(StoreError::NotFound);
        };
        if item.released_at_ms.is_none() {
            item.released_at_ms = Some(2);
            item.released_reason = Some(motivo);
        }
        Ok(())
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(self
            .sessoes()
            .into_iter()
            .find(|item| item.session_id == sessao))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        let Some((id, nome, x, y, _)) = dados_da_conta(conta) else {
            return Ok(Vec::new());
        };
        let mut personagem = super::super::testes_selecao::personagem(3, nome, id);
        personagem.account_id = conta;
        personagem.pos_x = x;
        personagem.pos_y = y;
        Ok(vec![personagem])
    }

    fn atributos_de_chat(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<AtributosDeChat, StoreError> {
        let _ = personagem;
        Ok(dados_da_conta(conta)
            .map(|(_, _, _, _, atributos)| atributos)
            .unwrap_or_else(AtributosDeChat::padrao))
    }
}

fn contas_quatro() -> Arc<contas::Contas> {
    let hash = contas::hash_de_senha("teste1234").expect("hash");
    let texto = ["teste01", "teste02", "teste03", "teste04"]
        .iter()
        .map(|login| format!("{login}:{hash}"))
        .collect::<Vec<_>>()
        .join("\n");
    Arc::new(contas::Contas::de_texto(&format!("{texto}\n")).expect("fonte"))
}

pub(super) fn servidor_com_conversa() -> (String, Arc<RepoConversa>) {
    let repo = RepoConversa::nova();
    let central = CentralDeConversa::com_termos(vec![b"idiota".to_vec(), b"merda".to_vec()]);
    let conversa: Arc<dyn ConversaNoCanal> = Arc::new(central);
    let sessoes = SessoesDoCanal::nova(
        Arc::clone(&repo) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    )
    .com_conversa(conversa);
    let bind = subir_com(contas_quatro(), Some(Arc::new(sessoes)));
    (bind, repo)
}
