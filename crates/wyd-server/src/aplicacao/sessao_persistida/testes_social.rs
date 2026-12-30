//! Testes do caso de uso de party e troca com dublê da porta de sessão.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use wyd_core::dominio::troca::OfertaDeTroca;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::sessao::{ReleaseReason, SessionSnapshot};
use wyd_core::modelo::troca::TrocaEntrePersonagens;
use wyd_core::porta::core_repository::StoreError;

use super::{ErroSessaoPersistida, ResultadoDaTroca, SessoesDoCanal};
use crate::dominio::canal::Canal;
use crate::dominio::conversa::{PresencaDeChat, ResultadoDeChat};
use crate::porta::bau::MoedaDoBau;
use crate::porta::conversa::{ConversaNoCanal, DestinoDeChat};
use crate::porta::repositorio_sessao::{RepositorioSessao, TrocaDePersonagem};

pub(super) struct RepoSocial {
    sessoes: HashMap<SessionId, SessionSnapshot>,
    personagens: HashMap<AccountId, PersonagemResumo>,
    planos: Mutex<Vec<TrocaEntrePersonagens>>,
    falhar: AtomicBool,
}

impl RepoSocial {
    pub(super) fn new() -> Self {
        Self {
            sessoes: HashMap::new(),
            personagens: HashMap::new(),
            planos: Mutex::new(Vec::new()),
            falhar: AtomicBool::new(false),
        }
    }

    pub(super) fn com_personagem(
        mut self,
        sessao: SessionId,
        mut personagem: PersonagemResumo,
    ) -> Self {
        let conta = personagem.account_id;
        personagem.character_id = CharacterId::novo(sessao.get());
        self.sessoes.insert(
            sessao,
            SessionSnapshot {
                session_id: sessao,
                account_id: conta,
                character_id: Some(personagem.character_id),
                group_id: 1,
                channel: 1,
                client_version: 7662,
                opened_at_ms: 1,
                released_at_ms: None,
                released_reason: None,
            },
        );
        self.personagens.insert(conta, personagem);
        self
    }
}

impl RepositorioSessao for RepoSocial {
    fn conta_por_login(&self, _login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok(None)
    }

    fn abrir_sessao(
        &self,
        _conta: AccountId,
        _grupo: i16,
        _canal: i16,
        _versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        Err(StoreError::Unavailable { retryable: false })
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
        Ok(self.sessoes.get(&sessao).cloned())
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<wyd_core::modelo::sessao::CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        Ok(self.personagens.get(&conta).cloned().into_iter().collect())
    }

    fn aplicar_troca_entre_jogadores(
        &self,
        troca: TrocaEntrePersonagens,
    ) -> Result<(), StoreError> {
        if self.falhar.load(Ordering::SeqCst) {
            return Err(StoreError::VersionConflict);
        }
        self.planos.lock().expect("planos").push(troca);
        Ok(())
    }

    fn aplicar_comercio(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _troca: TrocaDePersonagem,
    ) -> Result<(), StoreError> {
        Ok(())
    }

    fn aplicar_moeda_do_bau(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        _moeda: MoedaDoBau,
    ) -> Result<(), StoreError> {
        Ok(())
    }
}

#[derive(Default)]
struct ConversaFalsa {
    parties: Mutex<Vec<(SessionId, Option<u64>)>>,
}

impl ConversaNoCanal for ConversaFalsa {
    fn entrar(&self, _sessao: SessionId, _destino: Arc<dyn DestinoDeChat>) {}
    fn sair(&self, _sessao: SessionId) {}
    fn registrar(&self, _sessao: SessionId, _presenca: PresencaDeChat) {}
    fn atualizar_posicao(&self, _sessao: SessionId, _posicao: Ponto) {}
    fn atualizar_party(&self, sessao: SessionId, party: Option<u64>) {
        self.parties.lock().expect("parties").push((sessao, party));
    }
    fn processar(&self, _sessao: SessionId, _linha: &[u8]) -> Result<ResultadoDeChat, String> {
        Ok(ResultadoDeChat::Ignorado(
            crate::dominio::conversa::MotivoIgnorado::Comando,
        ))
    }
}

pub(super) fn personagem(sessao: u64, nivel: i32) -> PersonagemResumo {
    PersonagemResumo {
        character_id: CharacterId::novo(sessao),
        account_id: AccountId::novo(sessao),
        level: nivel,
        coin: 100,
        ..PersonagemResumo::default()
    }
}

fn item(index: i16) -> ItemResumo {
    ItemResumo {
        index,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

fn servico(repo: RepoSocial, conversa: Arc<ConversaFalsa>) -> SessoesDoCanal {
    SessoesDoCanal::nova(Arc::new(repo), Canal::novo(1, 1).expect("canal")).com_conversa(conversa)
}

#[test]
fn party_convida_aceita_transfere_sai_e_atualiza_chat() {
    let repo = RepoSocial::new()
        .com_personagem(SessionId::novo(1), personagem(1, 10))
        .com_personagem(SessionId::novo(2), personagem(2, 10))
        .com_personagem(SessionId::novo(3), personagem(3, 10));
    let conversa = Arc::new(ConversaFalsa::default());
    let app = servico(repo, Arc::clone(&conversa));
    let (a, b, c) = (SessionId::novo(1), SessionId::novo(2), SessionId::novo(3));
    app.party_convidar(a, b).expect("convite");
    let grupo = app.party_aceitar(a, b).expect("aceite");
    assert_eq!(app.party_de(a), Some(grupo));
    assert_eq!(app.membros_da_party(b), vec![a, b]);
    app.party_transferir_lider(a, b).expect("transferir");
    app.party_convidar(b, c).expect("novo líder convida");
    app.party_aceitar(b, c).expect("aceite C");
    app.party_sair(b).expect("líder sai");
    assert_eq!(app.membros_da_party(c), vec![a, c]);
    app.party_expulsar(a, c).expect("expulsar");
    assert!(app.party_de(c).is_none());
    let parties = conversa.parties.lock().expect("parties");
    assert!(parties.contains(&(a, Some(grupo))));
    assert!(parties.contains(&(b, None)) || parties.contains(&(b, Some(grupo))));
    assert!(parties.contains(&(c, None)));
}

#[test]
fn troca_so_efetiva_com_duas_confirmacoes_e_move_itens_e_ouro() {
    let mut a = personagem(1, 10);
    a.carry[0] = item(1001);
    let mut b = personagem(2, 10);
    b.carry[0] = item(2001);
    let repo = RepoSocial::new()
        .com_personagem(SessionId::novo(1), a)
        .com_personagem(SessionId::novo(2), b);
    let conversa = Arc::new(ConversaFalsa::default());
    let app = servico(repo, conversa);
    let (sa, sb) = (SessionId::novo(1), SessionId::novo(2));
    app.troca_pedir(sa, sb).expect("pedido");
    let id = app.troca_aceitar(sa, sb).expect("aceite");
    app.troca_ofertar(
        sa,
        OfertaDeTroca {
            slots: vec![0],
            moeda: 25,
        },
    )
    .expect("oferta A");
    app.troca_ofertar(
        sb,
        OfertaDeTroca {
            slots: vec![0],
            moeda: 10,
        },
    )
    .expect("oferta B");
    assert!(matches!(
        app.troca_confirmar(sa).expect("confirma A"),
        ResultadoDaTroca::Aguardando
    ));
    let resultado = app.troca_confirmar(sb).expect("confirma B");
    let ResultadoDaTroca::Efetivada(plano) = resultado else {
        panic!("dois lados confirmados deveriam efetivar");
    };
    assert_eq!(plano.a.sessao, sa);
    assert_eq!(plano.b.sessao, sb);
    assert_eq!(plano.a.moeda_depois, 85);
    assert_eq!(plano.b.moeda_depois, 115);
    assert_eq!(plano.a.itens[0].after_item.map(|i| i.index), Some(2001));
    assert_eq!(plano.b.itens[0].after_item.map(|i| i.index), Some(1001));
    assert!(app.troca_cancelar(sa).is_err());
    let _ = id;
}

#[test]
fn troca_com_falha_da_porta_devolve_erro_e_encerra_a_sessao() {
    let repo = RepoSocial::new()
        .com_personagem(SessionId::novo(1), personagem(1, 10))
        .com_personagem(SessionId::novo(2), personagem(2, 10));
    repo.falhar.store(true, Ordering::SeqCst);
    let conversa = Arc::new(ConversaFalsa::default());
    let app = servico(repo, conversa);
    let (sa, sb) = (SessionId::novo(1), SessionId::novo(2));
    app.troca_pedir(sa, sb).expect("pedido");
    app.troca_aceitar(sa, sb).expect("aceite");
    app.troca_confirmar(sa).expect("confirma A");
    let erro = app.troca_confirmar(sb).expect_err("falha atômica");
    assert!(matches!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::VersionConflict)
    ));
    assert!(app.troca_cancelar(sa).is_err(), "sessão já encerrada");
}
