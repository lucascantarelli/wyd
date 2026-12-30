//! Servidores de teste com comércio, baú e NPCs.

use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::{BauDeConta, PersonagemResumo};
use wyd_net::observability::Metricas;

use super::super::super::super::rede::RedeCpsock;
use super::super::super::super::servir_listener_com_rede;
use super::super::super::super::testes_movimento::PresencaFalsa;
use super::super::{contas_de, sessoes_de, sessoes_de_com, sessoes_de_com_mapa, DOIS};
use super::ComercioDeTeste;
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::npc::NpcPronto;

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
    subir_com_sessoes(npcs, catalogo, sessoes, Arc::clone(&comercio))
}

fn sessoes_de_equipe_com_comercio(
    iniciais: [PersonagemResumo; 2],
    comercio: Arc<ComercioDeTeste>,
) -> crate::aplicacao::sessao_persistida::SessoesDoCanal {
    let presenca = Arc::new(PresencaFalsa::default());
    let iniciais = iniciais
        .into_iter()
        .map(|personagem| (personagem.account_id.get(), personagem))
        .collect();
    let hp = Arc::new(Mutex::new(Vec::new()));
    let sessoes = sessoes_de_com_mapa(DOIS, presenca, false, comercio, iniciais, hp, None);
    let a = SessionId::novo(11);
    let b = SessionId::novo(12);
    sessoes.party_convidar(a, b).expect("convite de party");
    sessoes.party_aceitar(a, b).expect("aceite de party");
    sessoes
}

pub(crate) fn servidor_com_equipe_e_comercio(
    npcs: Vec<NpcPronto>,
    catalogo: Arc<CatalogoDeLoja>,
    iniciais: [PersonagemResumo; 2],
) -> (String, Arc<ComercioDeTeste>) {
    let comercio = Arc::new(ComercioDeTeste::default());
    let sessoes = sessoes_de_equipe_com_comercio(iniciais, Arc::clone(&comercio));
    subir_com_sessoes(npcs, catalogo, sessoes, Arc::clone(&comercio))
}

fn subir_com_sessoes(
    npcs: Vec<NpcPronto>,
    catalogo: Arc<CatalogoDeLoja>,
    sessoes: crate::aplicacao::sessao_persistida::SessoesDoCanal,
    comercio: Arc<ComercioDeTeste>,
) -> (String, Arc<ComercioDeTeste>) {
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
