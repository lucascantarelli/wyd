//! Injeção de queda depois de persistir, antes de responder, no baú e no comércio.

mod bau;
mod comercio;
mod repo;

use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::id::CharacterId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_net::observability::Metricas;
use wyd_protocol::codec::ofuscacao::decode_in_place;
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::rede::RedeCpsock;
use super::super::selecao::{bau as bau_do_cpsock, comercio as comercio_do_cpsock};
use super::super::servir_listener_com_rede;
use super::super::testes::{contas_de_teste, ler_resposta, par_tcp};
use super::super::visibilidade::CentralDeCena;
use super::repo::{escritor, escritor_falho};
use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::canal::Canal;
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::npc::NpcPronto;
use crate::porta::repositorio_sessao::RepositorioSessao;

use repo::RepoDeFalha;

fn pedido(frame: Vec<u8>) -> Pedido {
    let mut pacote = frame;
    decode_in_place(&mut pacote).expect("desofuscar pedido");
    let header = Header::decode(&pacote).expect("cabeçalho do pedido");
    Pedido {
        key_word: header.key_word,
        opcode: Opcode::from_wire(header.message_type),
        pacote,
        client_tick: header.client_tick,
    }
}

fn sessoes_de(repo: &Arc<RepoDeFalha>) -> SessoesDoCanal {
    SessoesDoCanal::nova(
        Arc::clone(repo) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    )
}

pub(super) fn sessao_aberta(sessoes: &SessoesDoCanal, personagem: CharacterId) -> SessaoAberta {
    let aberta = sessoes.abrir_para_login("teste01", 7662).expect("abertura");
    sessoes
        .selecionar_personagem(aberta.session_id, personagem)
        .expect("seleção");
    aberta
}

pub(super) fn cena_com_queda(
    aberta: &SessaoAberta,
    personagem: PersonagemResumo,
    npcs: Vec<NpcPronto>,
    catalogo: Arc<CatalogoDeLoja>,
) -> CentralDeCena {
    let central = CentralDeCena::com_npcs_e_catalogo(Arc::new(npcs), catalogo);
    central.registrar(aberta.session_id, escritor_falho(), personagem);
    central
}

pub(super) fn escritor_saudavel() -> (Escritor, TcpStream) {
    let (cliente, servidor) = par_tcp();
    cliente
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    (escritor(servidor), cliente)
}

pub(super) fn executar_bau(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    central: &CentralDeCena,
    frame: Vec<u8>,
) -> Result<(), super::super::Erro> {
    let pedido = pedido(frame);
    bau_do_cpsock::tratar(
        escritor,
        Some(sessoes),
        Some(aberta),
        Some(3),
        &pedido,
        Some(central),
    )
}

pub(super) fn executar_comercio(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    central: &CentralDeCena,
    frame: Vec<u8>,
) -> Result<(), super::super::Erro> {
    let pedido = pedido(frame);
    comercio_do_cpsock::tratar(
        escritor,
        Some(sessoes),
        Some(aberta),
        Some(3),
        &pedido,
        Some(central),
    )
}

pub(super) fn subir_reconexao(
    sessoes: &SessoesDoCanal,
    npcs: Vec<NpcPronto>,
    catalogo: Arc<CatalogoDeLoja>,
) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    let sessoes = sessoes.clone();
    std::thread::spawn(move || {
        let rede = RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
        let _ = servir_listener_com_rede(
            listener,
            contas_de_teste(),
            Some(Arc::new(sessoes)),
            None,
            rede,
            Arc::new(npcs),
            catalogo,
        );
    });
    bind
}

pub(super) fn ler_pacote(stream: &mut TcpStream, esperado: Opcode) -> Vec<u8> {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, esperado.wire());
    pacote
}

pub(super) fn id_do_pacote(pacote: &[u8]) -> u16 {
    Header::decode(pacote).expect("cabeçalho").id
}
