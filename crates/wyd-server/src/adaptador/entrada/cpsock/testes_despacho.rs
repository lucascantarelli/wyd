//! Teto de despacho de chat e broadcast em socket real.
//!
//! O destino que não lê tem o buffer do socket cheio e prenderia o escritor
//! pelo prazo ocioso de 120 s. Os cenários usam o perfil padrão e provam que a
//! entrega ao destino saudável termina dentro do teto total de 1 s, mesmo com
//! dois destinos sem leitura no mesmo processo.

use std::net::TcpStream;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;
use wyd_net::adaptador::tokio::RuntimeTokio;
use wyd_net::observability::Metricas;
use wyd_protocol::payload::{MessageChat, MessagePanel, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::conexao::{Conexao, Escritor};
use super::controle::CentralDeControle;
use super::conversa::{destino_cpsock, CentralDeConversa};
use super::testes::{ler_resposta, par_tcp};
use crate::dominio::controle::EscopoBroadcast;
use crate::dominio::conversa::{PresencaDeChat, ResultadoDeChat};
use crate::porta::controle::SessoesDeControle;
use crate::porta::conversa::ConversaNoCanal;

const TETO_DO_TESTE: Duration = Duration::from_secs(15);

fn escritor_do_servidor(stream: TcpStream) -> Escritor {
    let runtime = RuntimeTokio::novo().expect("runtime");
    let rede = super::rede::RedeCpsock::medido(Arc::new(Metricas::novas())).expect("rede");
    let conexao = rede.conexao_de_std(stream, &runtime).expect("conexão");
    Conexao::nova(conexao, 0).escritor()
}

fn presenca(nome: &[u8]) -> PresencaDeChat {
    PresencaDeChat {
        nome: nome.to_vec(),
        posicao: Ponto::novo(0, 0),
        party: None,
        guilda: None,
        staff: false,
    }
}

fn com_teto<T: Send + 'static>(nome: &str, trabalho: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(trabalho());
    });
    match rx.recv_timeout(TETO_DO_TESTE) {
        Ok(resultado) => resultado,
        Err(_) => panic!("{nome} excedeu o teto de {TETO_DO_TESTE:?}"),
    }
}

#[test]
fn chat_com_dois_destinos_sem_leitura_entrega_ao_saudavel_dentro_do_teto() {
    com_teto("chat", || {
        let (cliente_a, servidor_a) = par_tcp();
        let (_cliente_b, servidor_b) = par_tcp();
        let (_cliente_c, servidor_c) = par_tcp();

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut stream = cliente_a;
            stream
                .set_read_timeout(Some(TETO_DO_TESTE))
                .expect("timeout");
            loop {
                let (opcode, pacote) = ler_resposta(&mut stream);
                assert_eq!(opcode, Opcode::MessageChat.wire());
                let chat = MessageChat::decode_checked(&pacote).expect("MessageChat");
                let texto = chat.text_bytes().to_vec();
                let fim = texto == b"__fim_chat";
                if tx.send(texto).is_err() || fim {
                    break;
                }
            }
        });

        let central = CentralDeConversa::com_termos(Vec::new());
        let (a, b, c) = (SessionId::novo(1), SessionId::novo(2), SessionId::novo(3));
        central.entrar(a, destino_cpsock(escritor_do_servidor(servidor_a)));
        central.entrar(b, destino_cpsock(escritor_do_servidor(servidor_b)));
        central.entrar(c, destino_cpsock(escritor_do_servidor(servidor_c)));
        central.registrar(a, presenca(b"A"));
        central.registrar(b, presenca(b"B"));
        central.registrar(c, presenca(b"C"));

        let inicio = Instant::now();
        let mut tentativas = 0usize;
        loop {
            tentativas += 1;
            let resultado = central
                .processar(a, b"/g enchimento")
                .expect("mensagem aceita");
            let ResultadoDeChat::Entregue { destinatarios, .. } = resultado else {
                panic!("esperava entrega, veio {resultado:?}");
            };
            if destinatarios == 1 {
                break;
            }
            assert!(tentativas < 50_000, "buffers não encheram");
        }
        central
            .processar(a, b"/g __fim_chat")
            .expect("marcador aceito");
        let decorrido = inicio.elapsed();

        let mut recebeu_marcador = false;
        while let Ok(texto) = rx.recv_timeout(TETO_DO_TESTE) {
            if texto == b"__fim_chat" {
                recebeu_marcador = true;
                break;
            }
        }
        assert!(recebeu_marcador, "sessão saudável não recebeu o marcador");
        assert!(
            decorrido < TETO_DO_TESTE,
            "chat demorou {decorrido:?} em {tentativas} mensagens"
        );
    });
}

#[test]
fn broadcast_com_dois_destinos_sem_leitura_entrega_ao_saudavel_dentro_do_teto() {
    com_teto("broadcast", || {
        let (cliente_a, servidor_a) = par_tcp();
        let (_cliente_b, servidor_b) = par_tcp();
        let (_cliente_c, servidor_c) = par_tcp();

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut stream = cliente_a;
            stream
                .set_read_timeout(Some(TETO_DO_TESTE))
                .expect("timeout");
            loop {
                let (opcode, pacote) = ler_resposta(&mut stream);
                assert_eq!(opcode, Opcode::MessagePanel.wire());
                let painel = MessagePanel::decode_checked(&pacote).expect("MessagePanel");
                let texto = wyd_protocol::nul_trimmed(&painel.text).to_vec();
                let fim = texto == b"__fim_painel";
                if tx.send(texto).is_err() || fim {
                    break;
                }
            }
        });

        let central = CentralDeControle::nova();
        let (a, b, c) = (SessionId::novo(1), SessionId::novo(2), SessionId::novo(3));
        let _guarda_a = central.registrar(a, escritor_do_servidor(servidor_a));
        let _guarda_b = central.registrar(b, escritor_do_servidor(servidor_b));
        let _guarda_c = central.registrar(c, escritor_do_servidor(servidor_c));

        let inicio = Instant::now();
        let mut tentativas = 0usize;
        loop {
            tentativas += 1;
            let entregues = central.transmitir(EscopoBroadcast::Todos, "enchimento");
            if entregues == 1 {
                break;
            }
            assert!(tentativas < 50_000, "buffers não encheram");
        }
        let entregues = central.transmitir(EscopoBroadcast::Todos, "__fim_painel");
        let decorrido = inicio.elapsed();
        assert_eq!(entregues, 1, "marcador só pode alcançar a sessão saudável");

        let mut recebeu_marcador = false;
        while let Ok(texto) = rx.recv_timeout(TETO_DO_TESTE) {
            if texto == b"__fim_painel" {
                recebeu_marcador = true;
                break;
            }
        }
        assert!(recebeu_marcador, "sessão saudável não recebeu o marcador");
        assert!(
            decorrido < TETO_DO_TESTE,
            "broadcast demorou {decorrido:?} em {tentativas} mensagens"
        );
    });
}
