//! Sistema: QA, carga e convivência contra um listener local real.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use wyd_bots::coexistence_bot::{executar as conviver, Presenca};
use wyd_bots::config::{Alvo, PerfilCarga};
use wyd_bots::load_bot::executar as carregar;
use wyd_bots::qa_bot::{executar as qa, CENARIO_PROCESSO};
use wyd_bots::scenario_runner::{executar, Cenario, Resultado};

fn servidor(respostas: usize) -> (Alvo, std::thread::JoinHandle<()>) {
    servidor_status(vec!["200"; respostas])
}

fn servidor_status(statuses: Vec<&'static str>) -> (Alvo, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco: SocketAddr = listener.local_addr().expect("endereço");
    let handle = std::thread::spawn(move || {
        for (stream, status) in listener.incoming().take(statuses.len()).zip(statuses) {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let corpo = "{\"ok\":true}";
            let resposta = format!(
                "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                corpo.len()
            );
            let _ = stream.write_all(resposta.as_bytes());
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

#[test]
fn qa_para_no_primeiro_erro_com_status_e_sem_falha() {
    let (alvo, servidor) = servidor_status(vec!["200", "503"]);
    let relatorio = qa(alvo, &CENARIO_PROCESSO, Duration::from_millis(500));
    assert!(!relatorio.passou());
    assert_eq!(relatorio.passos.len(), 2);
    assert_eq!(relatorio.passos[0].obtido, Some(200));
    assert_eq!(relatorio.passos[1].obtido, Some(503));
    assert!(relatorio.falha.unwrap().contains("503"));
    servidor.join().unwrap();
}

#[test]
fn qa_sem_servidor_falha_com_obtido_none() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    drop(listener);
    let relatorio = qa(
        Alvo { endereco },
        &CENARIO_PROCESSO,
        Duration::from_millis(100),
    );
    assert!(!relatorio.passou());
    assert_eq!(relatorio.passos.len(), 1);
    assert_eq!(relatorio.passos[0].obtido, None);
    assert!(relatorio.falha.unwrap().contains("/health"));
}

#[test]
fn carga_isola_falha_de_um_bot_no_relatorio() {
    let (alvo, servidor) = servidor_status(vec!["200", "200", "200", "503"]);
    let relatorio = carregar(
        alvo,
        PerfilCarga {
            conexoes: 4,
            ..PerfilCarga::referencia()
        },
    )
    .expect("perfil válido");
    assert_eq!(relatorio.conexoes, 4);
    assert_eq!(relatorio.sucesso, 3);
    assert_eq!(relatorio.erros, 1);
    assert!(relatorio.p95_ms >= relatorio.p50_ms);
    servidor.join().unwrap();
}

#[test]
fn convivencia_conta_falha_isolada_por_cliente() {
    let (alvo, servidor) = servidor_status(vec!["200", "200", "503", "503"]);
    let presenca = conviver(alvo, 4, Duration::from_millis(500));
    assert_eq!(
        presenca,
        Presenca {
            saudaveis: 2,
            falhos: 2
        }
    );
    servidor.join().unwrap();
}

#[test]
fn scenario_runner_despacha_os_tres_cenarios() {
    let (alvo, servidor) = servidor(6);

    match executar(Cenario::QaProcesso, alvo).expect("cenário de QA") {
        Resultado::Qa(relatorio) => assert!(relatorio.passou()),
        outro => panic!("resultado inesperado: {outro:?}"),
    }
    match executar(
        Cenario::Carga(PerfilCarga {
            conexoes: 2,
            ..PerfilCarga::referencia()
        }),
        alvo,
    )
    .expect("cenário de carga")
    {
        Resultado::Carga(relatorio) => {
            assert_eq!(relatorio.sucesso, 2);
            assert_eq!(relatorio.erros, 0);
        }
        outro => panic!("resultado inesperado: {outro:?}"),
    }
    match executar(
        Cenario::Convivencia {
            clientes: 2,
            timeout_ms: 500,
        },
        alvo,
    )
    .expect("cenário de convivência")
    {
        Resultado::Convivencia(presenca) => assert_eq!(
            presenca,
            Presenca {
                saudaveis: 2,
                falhos: 0
            }
        ),
        outro => panic!("resultado inesperado: {outro:?}"),
    }
    servidor.join().unwrap();
}
