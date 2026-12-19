//! Sistema: QA, carga e convivência contra listener local e com dublês de porta.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use wyd_bots::adaptador::{
    ambiente::local::AmbienteLocal,
    cliente::http::{ClienteHttp, ConfiguracaoHttp, LIMITE_CORPO_PADRAO},
    relatorio::texto,
};
use wyd_bots::aplicacao::{
    executar_carga::executar as carregar,
    executar_cenario::{executar, executar_qa, Resultado},
    executar_convivencia::{executar as conviver, Presenca},
};
use wyd_bots::modelo::cenario::{Cenario, PerfilCarga};
use wyd_bots::modelo::passo::CENARIO_PROCESSO;
use wyd_bots::porta::ambiente::Alvo;
use wyd_bots::porta::{
    cliente_jogo::{ErroHttp, PortaDeCliente},
    relogio::PortaDeRelogio,
};

fn portas(alvo: Alvo) -> (Arc<dyn PortaDeCliente>, Arc<dyn PortaDeRelogio>) {
    (
        Arc::new(ClienteHttp::novo(alvo)),
        Arc::new(AmbienteLocal::novo(alvo)),
    )
}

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

fn servidor_corpo(tamanho: usize) -> (Alvo, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco: SocketAddr = listener.local_addr().expect("endereço");
    let handle = std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut buf = [0u8; 2048];
        let _ = stream.read(&mut buf);
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
        let corpo = vec![b'a'; tamanho];
        let _ = stream.write_all(&corpo);
    });
    (Alvo { endereco }, handle)
}

struct RelogioFixo(Instant);

impl PortaDeRelogio for RelogioFixo {
    fn agora(&self) -> Instant {
        self.0
    }
}

struct ClienteDuble {
    chamadas: AtomicUsize,
    respostas: Vec<Option<u16>>,
}

impl ClienteDuble {
    fn novo(respostas: Vec<Option<u16>>) -> Arc<Self> {
        Arc::new(Self {
            chamadas: AtomicUsize::new(0),
            respostas,
        })
    }
}

impl PortaDeCliente for ClienteDuble {
    fn status(&self, _rota: &str, _timeout: Duration) -> Result<u16, ErroHttp> {
        let indice = self.chamadas.fetch_add(1, Ordering::SeqCst);
        match self.respostas.get(indice) {
            Some(Some(status)) => Ok(*status),
            Some(None) => Err(ErroHttp::Leitura("falha simulada".to_string())),
            None => Ok(200),
        }
    }
}
#[test]
fn qa_do_processo_passa() {
    let (alvo, servidor) = servidor(2);
    let cliente = ClienteHttp::novo(alvo);
    let relogio = AmbienteLocal::novo(alvo);
    let relatorio = executar_qa(
        &cliente,
        &relogio,
        &CENARIO_PROCESSO,
        Duration::from_millis(500),
    );
    assert!(relatorio.passou(), "{}", texto::formatar(&relatorio));
    assert_eq!(relatorio.passos.len(), 2);
    servidor.join().unwrap();
}
#[test]
fn carga_mede_p95_e_taxa_de_erro() {
    let (alvo, servidor) = servidor(8);
    let (cliente, relogio) = portas(alvo);
    let relatorio = carregar(
        cliente,
        relogio,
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
    let (cliente, _) = portas(alvo);
    let presenca = conviver(cliente, 4, Duration::from_millis(500));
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
    let cliente = ClienteHttp::novo(alvo);
    let relogio = AmbienteLocal::novo(alvo);
    let relatorio = executar_qa(
        &cliente,
        &relogio,
        &CENARIO_PROCESSO,
        Duration::from_millis(500),
    );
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
    let alvo = Alvo { endereco };
    let cliente = ClienteHttp::novo(alvo);
    let relogio = AmbienteLocal::novo(alvo);
    let relatorio = executar_qa(
        &cliente,
        &relogio,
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
    let (cliente, relogio) = portas(alvo);
    let relatorio = carregar(
        cliente,
        relogio,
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
    let (cliente, _) = portas(alvo);
    let presenca = conviver(cliente, 4, Duration::from_millis(500));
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
fn aplicacao_despacha_os_tres_cenarios() {
    let (alvo, servidor) = servidor(6);
    let (cliente, relogio) = portas(alvo);
    match executar(Cenario::QaProcesso, cliente, relogio).expect("cenário de QA") {
        Resultado::Qa(relatorio) => assert!(relatorio.passou()),
        outro => panic!("resultado inesperado: {outro:?}"),
    }
    let (cliente, relogio) = portas(alvo);
    match executar(
        Cenario::Carga(PerfilCarga {
            conexoes: 2,
            ..PerfilCarga::referencia()
        }),
        cliente,
        relogio,
    )
    .expect("cenário de carga")
    {
        Resultado::Carga(relatorio) => {
            assert_eq!(relatorio.sucesso, 2);
            assert_eq!(relatorio.erros, 0);
        }
        outro => panic!("resultado inesperado: {outro:?}"),
    }
    let (cliente, _) = portas(alvo);
    let relogio: Arc<dyn PortaDeRelogio> = Arc::new(AmbienteLocal::novo(alvo));
    match executar(
        Cenario::Convivencia {
            clientes: 2,
            timeout_ms: 500,
        },
        cliente,
        relogio,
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
#[test]
fn qa_com_duble_usa_relogio_e_cliente_sem_socket() {
    let duble = ClienteDuble::novo(vec![Some(200), Some(503)]);
    let cliente: Arc<dyn PortaDeCliente> = duble.clone();
    let relogio: Arc<dyn PortaDeRelogio> = Arc::new(RelogioFixo(Instant::now()));
    let relatorio = executar_qa(
        cliente.as_ref(),
        relogio.as_ref(),
        &CENARIO_PROCESSO,
        Duration::from_millis(500),
    );
    assert!(!relatorio.passou());
    assert_eq!(relatorio.passos.len(), 2);
    assert_eq!(relatorio.passos[0].latencia_ms, 0);
    assert_eq!(duble.chamadas.load(Ordering::SeqCst), 2);
}
#[test]
fn carga_isola_falha_de_um_bot_com_duble() {
    let duble = ClienteDuble::novo(vec![None, Some(200), Some(200)]);
    let cliente: Arc<dyn PortaDeCliente> = duble.clone();
    let relogio: Arc<dyn PortaDeRelogio> = Arc::new(RelogioFixo(Instant::now()));
    let relatorio = carregar(
        cliente,
        relogio,
        PerfilCarga {
            conexoes: 3,
            ..PerfilCarga::referencia()
        },
    )
    .expect("perfil válido");
    assert_eq!(relatorio.sucesso, 2);
    assert_eq!(relatorio.erros, 1);
    assert_eq!(duble.chamadas.load(Ordering::SeqCst), 3);
}
#[test]
fn convivencia_conta_falha_isolada_com_duble() {
    let duble = ClienteDuble::novo(vec![None, Some(200), Some(200), Some(200)]);
    let cliente: Arc<dyn PortaDeCliente> = duble.clone();
    let presenca = conviver(cliente, 4, Duration::from_millis(500));
    assert_eq!(
        presenca,
        Presenca {
            saudaveis: 3,
            falhos: 1
        }
    );
    assert_eq!(duble.chamadas.load(Ordering::SeqCst), 4);
}

#[test]
fn cliente_http_aceita_corpo_exatamente_no_limite() {
    let (alvo, servidor) = servidor_corpo(LIMITE_CORPO_PADRAO);
    let cliente = ClienteHttp::novo(alvo);
    assert_eq!(
        cliente.status("/health", Duration::from_millis(500)),
        Ok(200)
    );
    servidor.join().unwrap();
}

#[test]
fn cliente_http_recusa_corpo_um_byte_acima_do_limite() {
    let (alvo, servidor) = servidor_corpo(LIMITE_CORPO_PADRAO + 1);
    let cliente = ClienteHttp::novo(alvo);
    assert_eq!(
        cliente.status("/health", Duration::from_millis(500)),
        Err(ErroHttp::RespostaGrande {
            limite: LIMITE_CORPO_PADRAO
        })
    );
    servidor.join().unwrap();
}

#[test]
fn cliente_http_recusa_cabecalho_incompleto_e_corpo_menor_que_content_length() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let respostas: [&[u8]; 2] = [
        b"HTTP/1.1 200 OK\r\nConnection: close\r\n",
        b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\nabc",
    ];
    let servidor = std::thread::spawn(move || {
        for resposta in respostas {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(resposta);
        }
    });
    let cliente = ClienteHttp::novo(Alvo { endereco });
    for _ in 0..2 {
        let erro = cliente
            .status("/health", Duration::from_millis(500))
            .expect_err("resposta truncada deve falhar");
        assert!(matches!(erro, ErroHttp::Leitura(_)), "{erro:?}");
    }
    servidor.join().unwrap();
}

#[test]
fn cliente_http_dispara_prazo_de_recebimento_em_resposta_atrasada() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let (liberar_tx, liberar_rx) = mpsc::channel();
    let servidor = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("aceita");
        let _ = liberar_rx.recv();
        drop(stream);
    });
    let configuracao = ConfiguracaoHttp {
        prazo_recebimento: Duration::from_millis(40),
        prazo_total: Duration::from_millis(500),
        ..ConfiguracaoHttp::padrao()
    };
    let cliente = ClienteHttp::com_configuracao(Alvo { endereco }, configuracao);
    let inicio = Instant::now();
    let erro = cliente
        .status("/health", Duration::from_millis(500))
        .expect_err("resposta atrasada deve falhar");
    assert_eq!(erro, ErroHttp::PrazoRecebimento);
    assert!(inicio.elapsed() < Duration::from_millis(400));
    liberar_tx.send(()).unwrap();
    servidor.join().unwrap();
}

#[test]
fn cliente_http_dispara_prazo_total_em_resposta_lenta() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let (parar_tx, parar_rx) = mpsc::channel();
    let servidor = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("aceita");
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        if stream
            .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n")
            .is_err()
        {
            return;
        }
        loop {
            if parar_rx.recv_timeout(Duration::from_millis(15)).is_ok() {
                break;
            }
            if stream.write_all(b"a").is_err() {
                break;
            }
        }
    });
    let configuracao = ConfiguracaoHttp {
        prazo_recebimento: Duration::from_millis(150),
        prazo_total: Duration::from_millis(300),
        ..ConfiguracaoHttp::padrao()
    };
    let cliente = ClienteHttp::com_configuracao(Alvo { endereco }, configuracao);
    let erro = cliente
        .status("/health", Duration::from_secs(1))
        .expect_err("envio lento deve estourar o prazo total");
    assert_eq!(erro, ErroHttp::PrazoTotal);
    parar_tx.send(()).unwrap();
    servidor.join().unwrap();
}

#[test]
fn cliente_http_prazo_zero_devolve_erro_tipado() {
    let cliente = ClienteHttp::novo(Alvo::local());
    assert_eq!(
        cliente.status("/health", Duration::ZERO),
        Err(ErroHttp::PrazoTotal)
    );
}

#[test]
fn qa_mapeia_prazo_de_recebimento_para_falha_do_relatorio() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let (liberar_tx, liberar_rx) = mpsc::channel();
    let servidor = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("aceita");
        let _ = liberar_rx.recv();
        drop(stream);
    });
    let configuracao = ConfiguracaoHttp {
        prazo_recebimento: Duration::from_millis(40),
        prazo_total: Duration::from_millis(500),
        ..ConfiguracaoHttp::padrao()
    };
    let alvo = Alvo { endereco };
    let cliente = ClienteHttp::com_configuracao(alvo, configuracao);
    let relogio = AmbienteLocal::novo(alvo);
    let relatorio = executar_qa(
        &cliente,
        &relogio,
        &CENARIO_PROCESSO,
        Duration::from_millis(500),
    );
    assert!(!relatorio.passou());
    assert_eq!(relatorio.passos.len(), 1);
    assert_eq!(relatorio.passos[0].obtido, None);
    let falha = relatorio.falha.expect("relatório guarda a falha");
    assert!(falha.contains("/health"), "{falha}");
    assert!(falha.contains("prazo de recebimento"), "{falha}");
    liberar_tx.send(()).unwrap();
    servidor.join().unwrap();
}
