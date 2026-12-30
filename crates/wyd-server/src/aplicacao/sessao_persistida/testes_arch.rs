//! Testes do caso de uso das quests oficiais e da criação do Arch com dublê.

use std::sync::{Arc, Mutex};

use wyd_core::dominio::arch::{
    planejar_conclusao_quest_arch, validar_criacao_arch, ConsumoDeArch, CriacaoDeArchGravada,
    ErroDeArch, EstadoDeArch, ItemConsumido, LugarDoItemArch, QuestArch, ITENS_QUEST_NOVO_COMECO,
    ITENS_QUEST_VIDA_ETERNA, PEDRA_DA_IMORTALIDADE, SEPHIROT_BASE, VAGA_ARCH,
};
use wyd_core::dominio::personagem::Classe;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::sessao::{ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::canal::Canal;
use crate::dominio::personagem::NovoPersonagem;
use crate::porta::repositorio_sessao::RepositorioSessao;

struct RepoArch {
    sessao: SessionSnapshot,
    conta: AccountId,
    personagem: CharacterId,
    estado: Mutex<EstadoDeArch>,
    quests: Mutex<Vec<QuestArch>>,
    criado: Mutex<Option<NovoPersonagem>>,
}

impl RepoArch {
    fn novo(estado: EstadoDeArch) -> Self {
        let conta = AccountId::novo(1);
        let personagem = CharacterId::novo(1);
        Self {
            sessao: SessionSnapshot {
                session_id: SessionId::novo(1),
                account_id: conta,
                character_id: Some(personagem),
                group_id: 1,
                channel: 1,
                client_version: 7662,
                opened_at_ms: 1,
                released_at_ms: None,
                released_reason: None,
            },
            conta,
            personagem,
            estado: Mutex::new(estado),
            quests: Mutex::new(Vec::new()),
            criado: Mutex::new(None),
        }
    }
}

impl RepositorioSessao for RepoArch {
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
        Ok((sessao == self.sessao.session_id).then(|| self.sessao.clone()))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<wyd_core::modelo::sessao::CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        let _ = conta;
        Ok(Vec::new())
    }

    fn estado_de_arch(&self, personagem: CharacterId) -> Result<Option<EstadoDeArch>, StoreError> {
        if personagem != self.personagem {
            return Ok(None);
        }
        Ok(Some(self.estado.lock().expect("estado").clone()))
    }

    fn concluir_quest_arch(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        personagem: CharacterId,
        quest: QuestArch,
    ) -> Result<Vec<ConsumoDeArch>, StoreError> {
        if personagem != self.personagem {
            return Err(StoreError::VersionConflict);
        }
        let mut estado = self.estado.lock().expect("estado");
        let plano = planejar_conclusao_quest_arch(&estado, quest)
            .map_err(|_| StoreError::VersionConflict)?;
        let consumo = plano
            .into_iter()
            .map(|item| consumir(&mut estado, item))
            .collect();
        estado.quests[quest.indice()] = true;
        drop(estado);
        self.quests.lock().expect("quests").push(quest);
        Ok(consumo)
    }

    fn criar_arch(
        &self,
        _sessao: SessionId,
        conta: AccountId,
        mortal: CharacterId,
        novo: NovoPersonagem,
    ) -> Result<CriacaoDeArchGravada, StoreError> {
        if conta != self.conta || mortal != self.personagem {
            return Err(StoreError::VersionConflict);
        }
        let mut estado = self.estado.lock().expect("estado");
        let criacao = validar_criacao_arch(&estado).map_err(|_| StoreError::VersionConflict)?;
        let mut consumo = Vec::with_capacity(2);
        for slot in [criacao.pedra_slot, criacao.sephirot_slot] {
            let indice = usize::from(slot);
            let esperado = estado.equip[indice];
            estado.equip[indice] = ItemResumo::VAZIO;
            consumo.push(ConsumoDeArch {
                lugar: LugarDoItemArch::Equipamento,
                slot,
                esperado,
                resultado: None,
            });
        }
        drop(estado);
        *self.criado.lock().expect("criado") = Some(novo);
        Ok(CriacaoDeArchGravada {
            arch_id: CharacterId::novo(99),
            consumo,
        })
    }
}

fn consumir(estado: &mut EstadoDeArch, item: ItemConsumido) -> ConsumoDeArch {
    let slot = usize::from(item.slot);
    let atual = match item.lugar {
        LugarDoItemArch::Equipamento => &mut estado.equip[slot],
        LugarDoItemArch::Mochila => &mut estado.mochila[slot],
    };
    let esperado = *atual;
    let resultado = (esperado.qty > 1).then(|| {
        let mut resultado = esperado;
        resultado.qty -= 1;
        *atual = resultado;
        resultado
    });
    if resultado.is_none() {
        *atual = ItemResumo::VAZIO;
    }
    ConsumoDeArch {
        lugar: item.lugar,
        slot: item.slot,
        esperado,
        resultado,
    }
}

fn estado(level: i32) -> EstadoDeArch {
    let mut mochila = [ItemResumo::VAZIO; 64];
    for (slot, indice) in ITENS_QUEST_VIDA_ETERNA
        .iter()
        .chain(ITENS_QUEST_NOVO_COMECO.iter())
        .enumerate()
    {
        mochila[slot] = item(*indice);
    }
    EstadoDeArch {
        nome: "Mortal".to_owned(),
        mortal: true,
        nivel: level,
        quests: [false, false],
        equip: [ItemResumo::VAZIO; 16],
        mochila,
        vaga_1_livre: true,
    }
}

fn item(indice: i16) -> ItemResumo {
    ItemResumo {
        index: indice,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

fn app(repo: Arc<RepoArch>) -> SessoesDoCanal {
    SessoesDoCanal::nova(
        repo as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    )
}

#[test]
fn quests_e_arch_completam_na_ordem_e_criam_na_vaga_1() {
    let repo = Arc::new(RepoArch::novo(estado(300)));
    let app = app(Arc::clone(&repo));
    let sessao = SessionId::novo(1);

    assert_eq!(
        app.concluir_quest_arch(sessao, QuestArch::NovoComeco),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::QuestPendente(
            QuestArch::ProcurarVidaEterna
        )))
    );
    assert!(repo.quests.lock().expect("quests").is_empty());
    let primeira = app
        .concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna)
        .expect("primeira quest");
    assert_eq!(
        primeira
            .iter()
            .map(|consumo| (consumo.lugar, consumo.slot, consumo.esperado.index))
            .collect::<Vec<_>>(),
        vec![
            (LugarDoItemArch::Mochila, 0, ITENS_QUEST_VIDA_ETERNA[0]),
            (LugarDoItemArch::Mochila, 1, ITENS_QUEST_VIDA_ETERNA[1]),
        ]
    );
    assert_eq!(
        app.concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::QuestJaConcluida(
            QuestArch::ProcurarVidaEterna
        )))
    );
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::QuestPendente(
            QuestArch::NovoComeco
        )))
    );
    app.concluir_quest_arch(sessao, QuestArch::NovoComeco)
        .expect("segunda quest");
    {
        let mut estado = repo.estado.lock().expect("estado");
        estado.quests = [false, false];
        estado.mochila[0] = ItemResumo::VAZIO;
    }
    assert_eq!(
        app.concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::ObjetivoNaoCumprido(
            QuestArch::ProcurarVidaEterna
        )))
    );
    {
        let mut estado = repo.estado.lock().expect("estado");
        estado.mochila[0] = item(ITENS_QUEST_VIDA_ETERNA[0]);
        estado.quests = [true, true];
    }
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::PedraNaoEquipada))
    );

    {
        let mut estado = repo.estado.lock().expect("estado");
        estado.equip[2] = item(PEDRA_DA_IMORTALIDADE);
        estado.equip[5] = item(SEPHIROT_BASE + 3);
    }
    let gravada = app.criar_arch(sessao).expect("arch");
    assert_eq!(gravada.arch_id, CharacterId::novo(99));
    assert_eq!(
        gravada
            .consumo
            .iter()
            .map(|consumo| (consumo.slot, consumo.esperado.index))
            .collect::<Vec<_>>(),
        vec![(2, PEDRA_DA_IMORTALIDADE), (5, SEPHIROT_BASE + 3),]
    );
    let criado = repo.criado.lock().expect("criado").clone().expect("novo");
    assert_eq!(criado.slot, VAGA_ARCH);
    assert_eq!(criado.nome, "Mortal");
    assert_eq!(criado.classe, Classe::Huntress);
    assert_eq!(
        repo.quests.lock().expect("quests").as_slice(),
        [QuestArch::ProcurarVidaEterna, QuestArch::NovoComeco]
    );
}

#[test]
fn arch_recusa_nao_mortal_nivel_e_vaga_ocupada() {
    let mut inicial = estado(299);
    inicial.equip[2] = item(PEDRA_DA_IMORTALIDADE);
    inicial.equip[3] = item(SEPHIROT_BASE);
    inicial.quests = [true, true];
    let repo = Arc::new(RepoArch::novo(inicial));
    let app = app(Arc::clone(&repo));
    let sessao = SessionId::novo(1);
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::NivelInsuficiente))
    );
    repo.estado.lock().expect("estado").nivel = 300;
    repo.estado.lock().expect("estado").mortal = false;
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::NaoMortal))
    );
    repo.estado.lock().expect("estado").mortal = true;
    repo.estado.lock().expect("estado").vaga_1_livre = false;
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::VagaOcupada))
    );
    assert!(repo.criado.lock().expect("criado").is_none());
}
