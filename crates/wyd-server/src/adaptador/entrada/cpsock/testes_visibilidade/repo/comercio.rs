//! Estado de comércio e do baú da conta e servidores de teste com catálogo/npcs.

use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::personagem::{BauDeConta, ItemBau, PersonagemResumo};
use wyd_core::porta::core_repository::StoreError;
use wyd_net::observability::Metricas;

use super::super::super::rede::RedeCpsock;
use super::super::super::servir_listener_com_rede;
use super::super::super::testes_movimento::PresencaFalsa;
use super::{contas_de, sessoes_de, sessoes_de_com, DOIS};
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::npc::NpcPronto;
use crate::dominio::quest::{EstadoDaQuest, Progresso};
use crate::porta::bau::{LocalDeItem, MoedaDoBau, MovimentoDoBau};
use crate::porta::quest::AlteracaoDeQuest;
use crate::porta::repositorio_sessao::TrocaDePersonagem;

/// Registro e injeção de falha do comércio e do baú nos testes CPSock.
#[derive(Default)]
pub(crate) struct ComercioDeTeste {
    pub(crate) falha: Mutex<Option<StoreError>>,
    pub(crate) registros: Mutex<Vec<TrocaDePersonagem>>,
    pub(crate) bau: Mutex<BauDeConta>,
    pub(crate) personagem_recarregado: Mutex<Option<PersonagemResumo>>,
    pub(crate) falha_bau: Mutex<Option<StoreError>>,
    pub(crate) leituras_itens_bau: Mutex<usize>,
    pub(crate) leituras_bau_completas: Mutex<usize>,
    pub(crate) slots_itens_bau: Mutex<Vec<u8>>,
    pub(crate) leituras_moeda_bau: Mutex<usize>,
    pub(crate) moedas_bau: Mutex<Vec<MoedaDoBau>>,
    pub(crate) movimentos_bau: Mutex<Vec<MovimentoDoBau>>,
    pub(crate) falha_moeda_bau: Mutex<Option<StoreError>>,
    pub(crate) falha_item_bau: Mutex<Option<StoreError>>,
    pub(crate) estado_quest: Mutex<EstadoDaQuest>,
    pub(crate) alteracoes_quest: Mutex<Vec<AlteracaoDeQuest>>,
    pub(crate) falha_quest: Mutex<Option<StoreError>>,
}

impl ComercioDeTeste {
    pub(crate) fn registros(&self) -> Vec<TrocaDePersonagem> {
        self.registros.lock().expect("registros").clone()
    }

    pub(crate) fn falhar_uma_vez(&self, erro: StoreError) {
        *self.falha.lock().expect("falha") = Some(erro);
    }

    pub(crate) fn com_bau(bau: BauDeConta) -> Self {
        Self {
            bau: Mutex::new(bau),
            ..Self::default()
        }
    }

    pub(crate) fn carregar_bau(&self) -> Result<BauDeConta, StoreError> {
        if let Some(erro) = self.falha_bau.lock().expect("falha_bau").take() {
            return Err(erro);
        }
        Ok(self.bau.lock().expect("bau").clone())
    }

    pub(crate) fn registro_carregar_bau(&self) -> Result<BauDeConta, StoreError> {
        *self
            .leituras_bau_completas
            .lock()
            .expect("leituras_bau_completas") += 1;
        self.carregar_bau()
    }

    pub(crate) fn registro_carregar_item_bau(
        &self,
        slot: u8,
    ) -> Result<Option<ItemBau>, StoreError> {
        *self.leituras_itens_bau.lock().expect("leituras_itens_bau") += 1;
        self.slots_itens_bau
            .lock()
            .expect("slots_itens_bau")
            .push(slot);
        self.carregar_bau()
            .map(|bau| bau.itens.into_iter().find(|item| item.slot == slot))
    }

    pub(crate) fn registro_carregar_moeda_bau(&self) -> Result<i64, StoreError> {
        *self.leituras_moeda_bau.lock().expect("leituras_moeda_bau") += 1;
        Ok(self.bau.lock().expect("bau").coin)
    }

    /// Contadores de leitura do baú: `(itens por slot, moeda)`.
    pub(crate) fn leituras_do_bau(&self) -> (usize, usize) {
        (
            *self.leituras_itens_bau.lock().expect("leituras_itens_bau"),
            *self.leituras_moeda_bau.lock().expect("leituras_moeda_bau"),
        )
    }

    /// Quantidade de leituras combinadas de moeda e itens do baú.
    pub(crate) fn leituras_bau_completas(&self) -> usize {
        *self
            .leituras_bau_completas
            .lock()
            .expect("leituras_bau_completas")
    }

    /// Slots do baú consultados nas leituras por slot.
    pub(crate) fn slots_do_bau_lidos(&self) -> Vec<u8> {
        self.slots_itens_bau
            .lock()
            .expect("slots_itens_bau")
            .clone()
    }

    pub(crate) fn falhar_bau_uma_vez(&self, erro: StoreError) {
        *self.falha_bau.lock().expect("falha_bau") = Some(erro);
    }

    pub(crate) fn moedas_bau(&self) -> Vec<MoedaDoBau> {
        self.moedas_bau.lock().expect("moedas_bau").clone()
    }

    pub(crate) fn movimentos_bau(&self) -> Vec<MovimentoDoBau> {
        self.movimentos_bau.lock().expect("movimentos_bau").clone()
    }

    pub(crate) fn falhar_moeda_uma_vez(&self, erro: StoreError) {
        *self.falha_moeda_bau.lock().expect("falha_moeda_bau") = Some(erro);
    }

    pub(crate) fn falhar_item_uma_vez(&self, erro: StoreError) {
        *self.falha_item_bau.lock().expect("falha_item_bau") = Some(erro);
    }

    pub(crate) fn aplicar_moeda(&self, moeda: MoedaDoBau) -> Result<(), StoreError> {
        if let Some(erro) = self.falha_moeda_bau.lock().expect("falha_moeda_bau").take() {
            return Err(erro);
        }
        self.bau.lock().expect("bau").coin = moeda.moeda_bau_resultante;
        self.moedas_bau.lock().expect("moedas_bau").push(moeda);
        Ok(())
    }

    pub(crate) fn estado_da_quest(&self) -> Result<EstadoDaQuest, StoreError> {
        if let Some(erro) = self.falha_quest.lock().expect("falha_quest").take() {
            return Err(erro);
        }
        Ok(*self.estado_quest.lock().expect("estado_quest"))
    }

    pub(crate) fn definir_quest(&self, progresso: Progresso, mortal: bool) {
        let mut estado = self.estado_quest.lock().expect("estado_quest");
        estado.progresso = progresso;
        estado.mortal = mortal;
    }

    pub(crate) fn alteracoes_quest(&self) -> Vec<AlteracaoDeQuest> {
        self.alteracoes_quest
            .lock()
            .expect("alteracoes_quest")
            .clone()
    }

    pub(crate) fn falhar_quest_uma_vez(&self, erro: StoreError) {
        *self.falha_quest.lock().expect("falha_quest") = Some(erro);
    }

    pub(crate) fn aplicar_quest(&self, alteracao: AlteracaoDeQuest) -> Result<(), StoreError> {
        if let Some(erro) = self.falha_quest.lock().expect("falha_quest").take() {
            return Err(erro);
        }
        if let Some(progresso) = Progresso::de_etapas(alteracao.etapa_resultante) {
            self.estado_quest.lock().expect("estado_quest").progresso = progresso;
        }
        self.alteracoes_quest
            .lock()
            .expect("alteracoes_quest")
            .push(alteracao);
        Ok(())
    }

    pub(crate) fn aplicar_item(&self, movimento: MovimentoDoBau) -> Result<(), StoreError> {
        if let Some(erro) = self.falha_item_bau.lock().expect("falha_item_bau").take() {
            return Err(erro);
        }
        let mut bau = self.bau.lock().expect("bau");
        for (local, resultado) in [
            (movimento.origem, movimento.origem_resultante),
            (movimento.destino, movimento.destino_resultante),
        ] {
            if let LocalDeItem::Bau { slot } = local {
                bau.itens.retain(|item| item.slot != slot);
                if let Some(item) = resultado {
                    bau.itens.push(ItemBau { slot, item });
                }
            }
        }
        bau.itens.sort_by_key(|item| item.slot);
        drop(bau);
        self.movimentos_bau
            .lock()
            .expect("movimentos_bau")
            .push(movimento);
        Ok(())
    }
}

fn servidor_com_bau_e_inicial(
    npcs: Vec<NpcPronto>,
    bau: BauDeConta,
    inicial: Option<PersonagemResumo>,
) -> (String, Arc<ComercioDeTeste>) {
    let presenca = Arc::new(PresencaFalsa::default());
    let comercio = Arc::new(ComercioDeTeste::com_bau(bau));
    let sessoes = sessoes_de_com(DOIS, presenca, false, Arc::clone(&comercio), inicial);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = servir_listener_com_rede(
            listener,
            contas_de(DOIS),
            Some(Arc::new(sessoes)),
            None,
            rede,
            Arc::new(npcs),
            Arc::new(CatalogoDeLoja::default()),
        );
    });
    (bind, comercio)
}

pub(crate) fn servidor_com_dois_clientes_com_npcs(npcs: Vec<NpcPronto>) -> String {
    let presenca = Arc::new(PresencaFalsa::default());
    let sessoes = sessoes_de(DOIS, presenca, false);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = servir_listener_com_rede(
            listener,
            contas_de(DOIS),
            Some(Arc::new(sessoes)),
            None,
            rede,
            Arc::new(npcs),
            Arc::new(CatalogoDeLoja::default()),
        );
    });
    bind
}

pub(crate) fn servidor_com_dois_clientes_com_npcs_e_bau(
    npcs: Vec<NpcPronto>,
    bau: BauDeConta,
) -> (String, Arc<ComercioDeTeste>) {
    servidor_com_bau_e_inicial(npcs, bau, None)
}

pub(crate) fn servidor_com_dois_clientes_com_npcs_e_bau_e_personagem(
    npcs: Vec<NpcPronto>,
    bau: BauDeConta,
    inicial: PersonagemResumo,
) -> (String, Arc<ComercioDeTeste>) {
    servidor_com_bau_e_inicial(npcs, bau, Some(inicial))
}

pub(crate) fn servidor_com_dois_clientes_com_npcs_e_comercio(
    npcs: Vec<NpcPronto>,
    catalogo: Arc<CatalogoDeLoja>,
    inicial: PersonagemResumo,
) -> (String, Arc<ComercioDeTeste>) {
    let presenca = Arc::new(PresencaFalsa::default());
    let comercio = Arc::new(ComercioDeTeste::default());
    let sessoes = sessoes_de_com(DOIS, presenca, false, Arc::clone(&comercio), Some(inicial));
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = servir_listener_com_rede(
            listener,
            contas_de(DOIS),
            Some(Arc::new(sessoes)),
            None,
            rede,
            Arc::new(npcs),
            catalogo,
        );
    });
    (bind, comercio)
}
