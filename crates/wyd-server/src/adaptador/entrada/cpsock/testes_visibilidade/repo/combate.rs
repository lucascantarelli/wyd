//! Servidor CPSock de teste com personagens de combate configuráveis.

use std::collections::HashMap;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_net::observability::Metricas;

use super::super::super::rede::RedeCpsock;
use super::super::super::servir_listener_com_rede;
use super::super::super::testes_movimento::PresencaFalsa;
use super::clientes::{ClienteDeTeste, DOIS, TRES};
use super::comercio::ComercioDeTeste;
use super::{contas_de, sessoes_de_com, sessoes_de_com_mapa, RegistroDeHp};
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::npc::NpcPronto;

mod especiais;
pub(crate) use especiais::{
    servidor_de_combate_com_cena, servidor_de_combate_com_portao_hp,
    servidor_de_combate_dois_com_rede, servidor_de_combate_tres_com_portao_hp,
};

fn subir_combate(
    clientes: &'static [ClienteDeTeste],
    personagens: Vec<PersonagemResumo>,
    catalogo: CatalogoDeHabilidades,
) -> (String, RegistroDeHp, Arc<PresencaFalsa>) {
    let mut iniciais = HashMap::new();
    for (indice, mut personagem) in personagens.into_iter().enumerate() {
        personagem.account_id = AccountId::novo(clientes[indice].conta);
        iniciais.insert(personagem.account_id.get(), personagem);
    }
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let presenca = Arc::new(PresencaFalsa::default());
    let sessoes = sessoes_de_com_mapa(
        clientes,
        Arc::clone(&presenca),
        false,
        Arc::new(ComercioDeTeste::default()),
        iniciais,
        Arc::clone(&hp),
        None,
    );
    sessoes.definir_habilidades(catalogo);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = servir_listener_com_rede(
            listener,
            contas_de(clientes),
            Some(Arc::new(sessoes)),
            None,
            rede,
            Arc::new(Vec::<NpcPronto>::new()),
            Arc::new(CatalogoDeLoja::default()),
        );
    });
    (bind, hp, presenca)
}

pub(crate) fn servidor_de_combate_com_habilidades(
    atacante: PersonagemResumo,
    alvo: PersonagemResumo,
    catalogo: CatalogoDeHabilidades,
) -> String {
    subir_combate(DOIS, vec![atacante, alvo], catalogo).0
}

pub(crate) fn servidor_de_combate_com_observador(
    atacante: PersonagemResumo,
    alvo: PersonagemResumo,
    observador: PersonagemResumo,
    catalogo: CatalogoDeHabilidades,
) -> (String, RegistroDeHp) {
    let (bind, hp, _presenca) = subir_combate(TRES, vec![atacante, alvo, observador], catalogo);
    (bind, hp)
}

pub(crate) fn servidor_de_combate_com_observador_e_presenca(
    atacante: PersonagemResumo,
    alvo: PersonagemResumo,
    observador: PersonagemResumo,
    catalogo: CatalogoDeHabilidades,
) -> (String, RegistroDeHp, Arc<PresencaFalsa>) {
    subir_combate(TRES, vec![atacante, alvo, observador], catalogo)
}

pub(crate) fn servidor_de_combate_com_comercio(
    atacante: PersonagemResumo,
    alvo: PersonagemResumo,
    observador: PersonagemResumo,
    catalogo: CatalogoDeHabilidades,
) -> (String, Arc<ComercioDeTeste>) {
    let mut iniciais = HashMap::new();
    for (indice, mut personagem) in [atacante, alvo, observador].into_iter().enumerate() {
        personagem.account_id = AccountId::novo(TRES[indice].conta);
        iniciais.insert(personagem.account_id.get(), personagem);
    }
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let comercio = Arc::new(ComercioDeTeste::default());
    let sessoes = sessoes_de_com_mapa(
        TRES,
        Arc::new(PresencaFalsa::default()),
        false,
        Arc::clone(&comercio),
        iniciais,
        hp,
        None,
    );
    sessoes.definir_habilidades(catalogo);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = servir_listener_com_rede(
            listener,
            contas_de(TRES),
            Some(Arc::new(sessoes)),
            None,
            rede,
            Arc::new(Vec::<NpcPronto>::new()),
            Arc::new(CatalogoDeLoja::default()),
        );
    });
    (bind, comercio)
}

pub(crate) fn servidor_de_combate_com_mobs_e_observadores(
    npcs: Vec<NpcPronto>,
    catalogo: Arc<CatalogoDeLoja>,
    habilidades: CatalogoDeHabilidades,
    personagens: [PersonagemResumo; 3],
) -> (String, Arc<ComercioDeTeste>) {
    let mut iniciais = HashMap::new();
    for (indice, mut personagem) in personagens.into_iter().enumerate() {
        personagem.account_id = AccountId::novo(TRES[indice].conta);
        iniciais.insert(personagem.account_id.get(), personagem);
    }
    let comercio = Arc::new(ComercioDeTeste::default());
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let sessoes = sessoes_de_com_mapa(
        TRES,
        Arc::new(PresencaFalsa::default()),
        false,
        Arc::clone(&comercio),
        iniciais,
        hp,
        None,
    );
    sessoes.definir_habilidades(habilidades);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = servir_listener_com_rede(
            listener,
            contas_de(TRES),
            Some(Arc::new(sessoes)),
            None,
            rede,
            Arc::new(npcs),
            catalogo,
        );
    });
    (bind, comercio)
}

pub(crate) fn servidor_de_combate_com_mobs(
    npcs: Vec<NpcPronto>,
    catalogo: Arc<CatalogoDeLoja>,
    habilidades: CatalogoDeHabilidades,
    inicial: PersonagemResumo,
) -> (String, Arc<ComercioDeTeste>) {
    let presenca = Arc::new(PresencaFalsa::default());
    let comercio = Arc::new(ComercioDeTeste::default());
    let sessoes = sessoes_de_com(DOIS, presenca, false, Arc::clone(&comercio), Some(inicial));
    sessoes.definir_habilidades(habilidades);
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
