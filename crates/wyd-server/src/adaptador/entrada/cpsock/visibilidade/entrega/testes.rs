use std::sync::Arc;

use wyd_core::modelo::id::SessionId;
use wyd_net::adaptador::tokio::RuntimeTokio;
use wyd_net::observability::Metricas;
use wyd_protocol::payload::Action;

use super::super::fila::FilaDeSaida;
use super::{despachar_movimento, FalhasDeCreateMob};
use crate::adaptador::entrada::cpsock::conexao::Conexao;
use crate::adaptador::entrada::cpsock::rede::RedeCpsock;
use crate::adaptador::entrada::cpsock::testes::par_tcp;
use crate::dominio::visibilidade::DeltaDeVisibilidade;

#[test]
fn criar_e_acao_sem_create_mob_registra_falha_sem_panico() {
    let (_cliente, servidor) = par_tcp();
    let runtime = RuntimeTokio::novo().expect("runtime");
    let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
    let conexao = rede.conexao_de_std(servidor, &runtime).expect("conexão");
    let escritor = Conexao::nova(conexao, 0).escritor();
    let fila = FilaDeSaida::nova(SessionId::novo(11), escritor);
    let action = Action {
        pos_x: 100,
        pos_y: 100,
        effect: 0,
        speed: 2,
        route: [0; 24],
        target_x: 116,
        target_y: 100,
    };
    let mut falhas = FalhasDeCreateMob::novo();

    let contagem = despachar_movimento(
        &fila,
        DeltaDeVisibilidade::CriarEAcao,
        None,
        11,
        77,
        &action,
        &mut falhas,
    );

    assert_eq!(
        (contagem.acoes, contagem.remocoes, contagem.criacoes),
        (0, 0, 0),
        "sem CreateMob não enfileira Action, RemoveMob nem criação"
    );
    assert_eq!(falhas.total(), 1, "ausência conta como falha de construção");
    let mut avisos = Vec::new();
    falhas.drenar_avisos(&mut avisos);
    assert_eq!(avisos.len(), 1, "um aviso por lote");
    assert_eq!(avisos[0].nivel, "warn");
    assert!(
        avisos[0].campos.contains("erro=criar_mob_ausente"),
        "aviso identifica a ausência: {}",
        avisos[0].campos
    );
}
