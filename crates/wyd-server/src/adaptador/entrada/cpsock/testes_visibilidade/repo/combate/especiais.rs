//! Servidores de combate com portão de HP, perfil de rede e cena injetada.

use std::collections::HashMap;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_net::observability::Metricas;
use wyd_net::porta::relogio::Relogio;

use super::super::super::super::listener::atender_listener_com_cena;
use super::super::super::super::rede::RedeCpsock;
use super::super::super::super::testes_movimento::PresencaFalsa;
use super::super::super::super::visibilidade::CentralDeCena;
use super::super::clientes::{DOIS, TRES};
use super::super::comercio::ComercioDeTeste;
use super::super::{contas_de, sessoes_de_com_mapa, PortaoDeHp, RegistroDeHp};
use crate::aplicacao::sessao_persistida::SessoesDoCanal;

pub(crate) fn servidor_de_combate_com_portao_hp(
    atacante: PersonagemResumo,
    alvo: PersonagemResumo,
    catalogo: CatalogoDeHabilidades,
    hp: RegistroDeHp,
    portao: Arc<PortaoDeHp>,
    cena: Arc<CentralDeCena>,
) -> (String, Arc<ComercioDeTeste>, Arc<SessoesDoCanal>) {
    let mut iniciais = HashMap::new();
    for (indice, mut personagem) in [atacante, alvo].into_iter().enumerate() {
        personagem.account_id = AccountId::novo(DOIS[indice].conta);
        iniciais.insert(personagem.account_id.get(), personagem);
    }
    let comercio = Arc::new(ComercioDeTeste::default());
    let sessoes = sessoes_de_com_mapa(
        DOIS,
        Arc::new(PresencaFalsa::default()),
        false,
        Arc::clone(&comercio),
        iniciais,
        hp,
        Some(portao),
    );
    sessoes.definir_habilidades(catalogo);
    let sessoes = Arc::new(sessoes);
    let sessoes_listener = Arc::clone(&sessoes);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = atender_listener_com_cena(
            listener,
            contas_de(DOIS),
            Some(sessoes_listener),
            None,
            rede,
            cena,
            |_| Ok(()),
        );
    });
    (bind, comercio, sessoes)
}

pub(crate) fn servidor_de_combate_tres_com_portao_hp(
    atacante: PersonagemResumo,
    atacante2: PersonagemResumo,
    alvo: PersonagemResumo,
    catalogo: CatalogoDeHabilidades,
    hp: RegistroDeHp,
    portao: Arc<PortaoDeHp>,
    cena: Arc<CentralDeCena>,
) -> (String, Arc<ComercioDeTeste>, Arc<SessoesDoCanal>) {
    let mut iniciais = HashMap::new();
    for (indice, mut personagem) in [atacante, atacante2, alvo].into_iter().enumerate() {
        personagem.account_id = AccountId::novo(TRES[indice].conta);
        iniciais.insert(personagem.account_id.get(), personagem);
    }
    let comercio = Arc::new(ComercioDeTeste::default());
    let sessoes = sessoes_de_com_mapa(
        TRES,
        Arc::new(PresencaFalsa::default()),
        false,
        Arc::clone(&comercio),
        iniciais,
        hp,
        Some(portao),
    );
    sessoes.definir_habilidades(catalogo);
    let sessoes = Arc::new(sessoes);
    let sessoes_listener = Arc::clone(&sessoes);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = atender_listener_com_cena(
            listener,
            contas_de(TRES),
            Some(sessoes_listener),
            None,
            rede,
            cena,
            |_| Ok(()),
        );
    });
    (bind, comercio, sessoes)
}

pub(crate) fn servidor_de_combate_dois_com_rede(
    atacante: PersonagemResumo,
    alvo: PersonagemResumo,
    perfil: PerfilDeRede,
    relogio: Arc<dyn Relogio>,
    cena: Arc<CentralDeCena>,
) -> (String, Arc<ComercioDeTeste>, Arc<SessoesDoCanal>) {
    let mut iniciais = HashMap::new();
    for (indice, mut personagem) in [atacante, alvo].into_iter().enumerate() {
        personagem.account_id = AccountId::novo(DOIS[indice].conta);
        iniciais.insert(personagem.account_id.get(), personagem);
    }
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let comercio = Arc::new(ComercioDeTeste::default());
    let sessoes = sessoes_de_com_mapa(
        DOIS,
        Arc::new(PresencaFalsa::default()),
        false,
        Arc::clone(&comercio),
        iniciais,
        hp,
        None,
    );
    let sessoes = Arc::new(sessoes);
    let sessoes_listener = Arc::clone(&sessoes);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::com_perfil_e_relogio(perfil, Arc::new(Metricas::novas()), relogio)
            .expect("rede");
        let _ = atender_listener_com_cena(
            listener,
            contas_de(DOIS),
            Some(sessoes_listener),
            None,
            rede,
            cena,
            |_| Ok(()),
        );
    });
    (bind, comercio, sessoes)
}

pub(crate) fn servidor_de_combate_com_cena(
    atacante: PersonagemResumo,
    alvo: PersonagemResumo,
    catalogo: CatalogoDeHabilidades,
    hp: RegistroDeHp,
    cena: Arc<CentralDeCena>,
) -> (String, Arc<ComercioDeTeste>, Arc<SessoesDoCanal>) {
    let mut iniciais = HashMap::new();
    for (indice, mut personagem) in [atacante, alvo].into_iter().enumerate() {
        personagem.account_id = AccountId::novo(DOIS[indice].conta);
        iniciais.insert(personagem.account_id.get(), personagem);
    }
    let comercio = Arc::new(ComercioDeTeste::default());
    let sessoes = sessoes_de_com_mapa(
        DOIS,
        Arc::new(PresencaFalsa::default()),
        false,
        Arc::clone(&comercio),
        iniciais,
        hp,
        None,
    );
    sessoes.definir_habilidades(catalogo);
    let sessoes = Arc::new(sessoes);
    let sessoes_listener = Arc::clone(&sessoes);
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = atender_listener_com_cena(
            listener,
            contas_de(DOIS),
            Some(sessoes_listener),
            None,
            rede,
            cena,
            |_| Ok(()),
        );
    });
    (bind, comercio, sessoes)
}
