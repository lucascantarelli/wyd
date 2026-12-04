//! Sistema: QA, carga e convivência contra um listener local real.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use wyd_bots::coexistence_bot::{executar as conviver, Presenca};
use wyd_bots::config::{Alvo, PerfilCarga};
use wyd_bots::load_bot::executar as carregar;
use wyd_bots::qa_bot::{executar as qa, CENARIO_PROCESSO};

fn servidor(respostas: usize) -> (Alvo, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco: SocketAddr = listener.local_addr().expect("endereço");
    let handle = std::thread::spawn(move || {
        for stream in listener.incoming().take(respostas) {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}",
            );
        }
    });
    (Alvo { endereco }, handle)
}

#[test]
fn qa_do_processo_passa() {
    let (alvo, servidor) = servidor(2);
    let relatorio = qa(alvo, &CENARIO_PROCESSO, Duration::from_millis(500));
    assert!(relatorio.passou(), "{}", relatorio.texto());
    assert_eq!(relatorio.passos.len(), 2);
    servidor.join().unwrap();
}

#[test]
fn carga_mede_p95_e_taxa_de_erro() {
    let (alvo, servidor) = servidor(8);
    let relatorio = carregar(
        alvo,
        PerfilCarga {
            conexoes: 8,
            ..PerfilCarga::referencia()
        },
    )
    .expect("perfil válido");
    assert_eq!(relatorio.sucesso, 8);
    assert_eq!(relatorio.erros, 0);
    assert!(relatorio.p95_ms >= relatorio.p50_ms);
    servidor.join().unwrap();
}

#[test]
fn convivencia_simultanea_nao_derruba_cliente() {
    let (alvo, servidor) = servidor(4);
    let presenca = conviver(alvo, 4, Duration::from_millis(500));
    assert_eq!(
        presenca,
        Presenca {
            saudaveis: 4,
            falhos: 0
        }
    );
    servidor.join().unwrap();
}
