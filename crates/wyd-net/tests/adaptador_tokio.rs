//! Integração do adaptador Tokio (`N4`) sobre sockets reais em loopback.
//!
//! Cada recusa é provada pelo motivo estável em `Erro::Recusa` e no contador de
//! `Metricas`; os tetos, a taxa e os prazos vêm do perfil injetado, como no servidor.
//! A fachada síncrona (`ConexaoDeRede`) e o `RuntimeTokio` são provados num socket real
//! com cliente padrão bloqueante, sem `sleep` de sincronização.

use std::io::Read;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use wyd_net::adaptador::tokio::{
    conectar_com_prazo, ConexaoDeRede, ConexaoTokio, ListenerTokio, RelogioTokio, RuntimeTokio,
};
use wyd_net::aplicacao::aceitar_conexao::ControleDeConexoes;
use wyd_net::aplicacao::drenar_saida;
use wyd_net::aplicacao::manter_sessao::{FaseSessao, SessaoDeRede};
use wyd_net::backpressure::FilaSaida;
use wyd_net::error::{Erro, MotivoDeRecusa};
use wyd_net::modelo::limite::MAX_BLOCO;
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_net::observability::Metricas;
use wyd_net::porta::transporte::Transporte;

fn ip() -> IpAddr {
    "127.0.0.1".parse().unwrap()
}

fn perfil_pequeno(por_ip: usize, total: usize) -> PerfilDeRede {
    PerfilDeRede {
        max_conexoes_por_ip: por_ip,
        max_conexoes_por_shard: total,
        ..PerfilDeRede::medido()
    }
}

async fn ler_ate(
    sessao: &mut SessaoDeRede<wyd_net::adaptador::tokio::ConexaoTokio>,
    buf: &mut [u8],
) {
    let mut lidos = 0;
    while lidos < buf.len() {
        let n = sessao.ler(&mut buf[lidos..]).await.expect("leitura");
        assert!(n > 0, "EOF antes de completar o bloco");
        lidos += n;
    }
}

async fn ler_exato_tokio(conexao: &mut ConexaoTokio, destino: &mut [u8], prazo: Duration) {
    let mut lidos = 0;
    while lidos < destino.len() {
        let n = Transporte::ler_com_timeout(conexao, &mut destino[lidos..], prazo)
            .await
            .expect("leitura");
        assert!(n > 0, "EOF antes de completar o bloco");
        lidos += n;
    }
}

fn ler_exato_bloqueante(
    runtime: &RuntimeTokio,
    conexao: &mut ConexaoTokio,
    destino: &mut [u8],
    prazo: Duration,
) {
    let mut lidos = 0;
    while lidos < destino.len() {
        let n = runtime
            .bloquear(Transporte::ler_com_timeout(
                conexao,
                &mut destino[lidos..],
                prazo,
            ))
            .expect("leitura");
        assert!(n > 0, "EOF antes de completar o bloco");
        lidos += n;
    }
}

#[tokio::test]
async fn conexao_real_aceita_transporta_bytes_e_conta_metricas() {
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let metricas = Arc::new(Metricas::novas());
    let perfil = PerfilDeRede::medido();
    let controle = ControleDeConexoes::novo(&perfil, metricas.clone()).unwrap();
    let cliente = tokio::spawn(async move {
        let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
        let mut c = conectar_com_prazo(endereco, prazo).await.unwrap();
        Transporte::escrever_com_timeout(&mut c, b"ping", prazo)
            .await
            .unwrap();
        let mut buf = [0u8; 4];
        ler_exato_tokio(&mut c, &mut buf, prazo).await;
        assert_eq!(&buf, b"pong");
        Transporte::encerrar(&mut c).await.unwrap();
        let mut fim = [0u8; 1];
        assert_eq!(
            Transporte::ler_com_timeout(&mut c, &mut fim, prazo)
                .await
                .unwrap(),
            0
        );
    });
    let (conexao, par) = listener.aceitar().await.unwrap();
    assert_eq!(par.ip(), ip());
    let permissao = controle.abrir(par.ip()).unwrap();
    let mut sessao = SessaoDeRede::nova(
        conexao,
        &perfil,
        Arc::new(RelogioTokio::novo()),
        metricas.clone(),
    )
    .unwrap();
    let mut buf = [0u8; 4];
    ler_ate(&mut sessao, &mut buf).await;
    assert_eq!(&buf, b"ping");
    assert_eq!(sessao.fase(), FaseSessao::Handshake);
    sessao.autenticar().unwrap();
    assert_eq!(sessao.fase(), FaseSessao::Autenticada);
    sessao.consumir_taxa().unwrap();
    sessao.escrever(b"pong").await.unwrap();
    let mut fim = [0u8; 1];
    assert_eq!(sessao.ler(&mut fim).await.unwrap(), 0, "EOF do cliente");
    drop(sessao);
    cliente.await.unwrap();
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_connections_open 1"), "{texto}");
    assert!(texto.contains("wyd_net_bytes_in_total 4"), "{texto}");
    assert!(texto.contains("wyd_net_bytes_out_total 4"), "{texto}");
    drop(permissao);
    assert!(metricas.render().contains("wyd_net_connections_open 0"));
}

#[tokio::test]
async fn terceira_conexao_real_do_mesmo_ip_recusa_too_many_per_ip() {
    let perfil = perfil_pequeno(2, 10);
    let metricas = Arc::new(Metricas::novas());
    let controle = ControleDeConexoes::novo(&perfil, metricas.clone()).unwrap();
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let mut clientes = Vec::new();
    for _ in 0..3 {
        clientes.push(TcpStream::connect(endereco).await.unwrap());
    }
    let (_c1, par1) = listener.aceitar().await.unwrap();
    let p1 = controle.abrir(par1.ip()).unwrap();
    let (_c2, par2) = listener.aceitar().await.unwrap();
    let _p2 = controle.abrir(par2.ip()).unwrap();
    let (_c3, par3) = listener.aceitar().await.unwrap();
    let erro = controle.abrir(par3.ip()).expect_err("teto por IP esgotado");
    assert!(
        matches!(
            erro,
            Erro::Recusa {
                motivo: MotivoDeRecusa::TooManyPerIp,
                maximo: 2
            }
        ),
        "erro: {erro:?}"
    );
    assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TooManyPerIp));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 1);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 0);
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_rejections_by_reason_total{reason=\"TooManyPerIp\"} 1"));
    drop(p1);
    let _p3 = controle.abrir(par3.ip()).expect("vaga liberada");
    drop((clientes, _c1, _c2, _c3));
}

#[tokio::test]
async fn capacidade_total_do_shard_recusa_too_many_total() {
    let perfil = perfil_pequeno(10, 2);
    let metricas = Arc::new(Metricas::novas());
    let controle = ControleDeConexoes::novo(&perfil, metricas.clone()).unwrap();
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let mut clientes = Vec::new();
    for _ in 0..3 {
        clientes.push(TcpStream::connect(endereco).await.unwrap());
    }
    let (_c1, par1) = listener.aceitar().await.unwrap();
    let _p1 = controle.abrir(par1.ip()).unwrap();
    let (_c2, par2) = listener.aceitar().await.unwrap();
    let _p2 = controle.abrir(par2.ip()).unwrap();
    let (_c3, par3) = listener.aceitar().await.unwrap();
    let erro = controle
        .abrir(par3.ip())
        .expect_err("capacidade total esgotada");
    assert!(
        matches!(
            erro,
            Erro::Recusa {
                motivo: MotivoDeRecusa::TooManyTotal,
                maximo: 2
            }
        ),
        "erro: {erro:?}"
    );
    assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TooManyTotal));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 1);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 0);
    assert!(metricas
        .render()
        .contains("wyd_net_rejections_by_reason_total{reason=\"TooManyTotal\"} 1"));
    drop((clientes, _c1, _c2, _c3));
}

#[tokio::test]
async fn handshake_sem_bytes_recusa_com_timeout_handshake() {
    let perfil = PerfilDeRede {
        timeout_handshake_ms: 100,
        ..PerfilDeRede::medido()
    };
    let metricas = Arc::new(Metricas::novas());
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let _cliente = TcpStream::connect(endereco).await.unwrap();
    let conexao = listener.accept().await.unwrap();
    let mut sessao = SessaoDeRede::nova(
        conexao,
        &perfil,
        Arc::new(RelogioTokio::novo()),
        metricas.clone(),
    )
    .unwrap();
    let mut buf = [0u8; 4];
    let erro = sessao.ler(&mut buf).await.expect_err("handshake mudo");
    assert!(
        matches!(
            erro,
            Erro::Recusa {
                motivo: MotivoDeRecusa::TimeoutHandshake,
                maximo: 100
            }
        ),
        "erro: {erro:?}"
    );
    assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TimeoutHandshake));
    assert_eq!(
        metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutHandshake),
        1
    );
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_timeouts_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_rejections_by_reason_total{reason=\"TimeoutHandshake\"} 1"));
}

#[tokio::test]
async fn sessao_autenticada_ociosa_recusa_com_timeout_idle() {
    let perfil = PerfilDeRede {
        timeout_handshake_ms: 1_000,
        timeout_ocioso_ms: 100,
        ..PerfilDeRede::medido()
    };
    let metricas = Arc::new(Metricas::novas());
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let _cliente = TcpStream::connect(endereco).await.unwrap();
    let conexao = listener.accept().await.unwrap();
    let mut sessao = SessaoDeRede::nova(
        conexao,
        &perfil,
        Arc::new(RelogioTokio::novo()),
        metricas.clone(),
    )
    .unwrap();
    sessao.autenticar().unwrap();
    let mut buf = [0u8; 4];
    let erro = sessao.ler(&mut buf).await.expect_err("sessão ociosa");
    assert!(
        matches!(
            erro,
            Erro::Recusa {
                motivo: MotivoDeRecusa::TimeoutIdle,
                maximo: 100
            }
        ),
        "erro: {erro:?}"
    );
    assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TimeoutIdle));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutIdle), 1);
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_timeouts_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_rejections_by_reason_total{reason=\"TimeoutIdle\"} 1"));
}

#[tokio::test]
async fn taxa_excedida_em_conexao_real_recusa_com_rate_limited() {
    let perfil = PerfilDeRede {
        taxa_por_segundo: 1,
        rajada: 1,
        ..PerfilDeRede::medido()
    };
    let metricas = Arc::new(Metricas::novas());
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let _cliente = TcpStream::connect(endereco).await.unwrap();
    let conexao = listener.accept().await.unwrap();
    let mut sessao = SessaoDeRede::nova(
        conexao,
        &perfil,
        Arc::new(RelogioTokio::novo()),
        metricas.clone(),
    )
    .unwrap();
    sessao.consumir_taxa().unwrap();
    let erro = sessao.consumir_taxa().expect_err("rajada esgotada");
    assert!(
        matches!(
            erro,
            Erro::Recusa {
                motivo: MotivoDeRecusa::RateLimited,
                maximo: 1
            }
        ),
        "erro: {erro:?}"
    );
    assert_eq!(erro.motivo(), Some(MotivoDeRecusa::RateLimited));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::RateLimited), 1);
    assert!(metricas
        .render()
        .contains("wyd_net_rejections_by_reason_total{reason=\"RateLimited\"} 1"));
}

#[tokio::test]
async fn cliente_conecta_com_prazo_e_recusa_porta_fechada() {
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let cliente = tcp_conecta_com_prazo(endereco).await;
    let servidor = listener.accept().await.unwrap();
    drop((cliente, servidor, listener));
    let erro = conectar_com_prazo(endereco, Duration::from_millis(200))
        .await
        .expect_err("porta fechada");
    assert!(matches!(erro, Erro::Io(_)), "erro: {erro:?}");
}

async fn tcp_conecta_com_prazo(
    endereco: std::net::SocketAddr,
) -> wyd_net::adaptador::tokio::ConexaoTokio {
    conectar_com_prazo(endereco, Duration::from_secs(2))
        .await
        .expect("conecta")
}

#[tokio::test]
async fn drenar_saida_escreve_em_ordem_no_socket_real() {
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let cliente = tokio::spawn(async move {
        let mut c = TcpStream::connect(endereco).await.unwrap();
        let mut buf = vec![0u8; 6];
        c.read_exact(&mut buf).await.unwrap();
        buf
    });
    let mut conexao = listener.accept().await.unwrap();
    let metricas = Metricas::novas();
    let fila = FilaSaida::nova(2).unwrap();
    let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
    drenar_saida::enviar(&mut conexao, &fila, b"abc", &metricas, prazo)
        .await
        .unwrap();
    drenar_saida::enviar(&mut conexao, &fila, b"def", &metricas, prazo)
        .await
        .unwrap();
    let recebido = cliente.await.unwrap();
    assert_eq!(&recebido, b"abcdef");
    assert!(metricas.render().contains("wyd_net_bytes_out_total 6"));
}

#[test]
fn fachada_sincrona_transporta_bytes_em_socket_real() {
    let runtime = RuntimeTokio::novo().unwrap();
    let listener = runtime
        .bloquear(ListenerTokio::bind("127.0.0.1:0"))
        .unwrap();
    let endereco = listener.local_addr().unwrap();
    let metricas = Arc::new(Metricas::novas());
    let perfil = PerfilDeRede::medido();
    let cliente = std::thread::spawn(move || {
        let runtime = RuntimeTokio::novo().unwrap();
        let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
        let mut conexao = runtime
            .bloquear(conectar_com_prazo(endereco, prazo))
            .unwrap();
        runtime
            .bloquear(Transporte::escrever_com_timeout(
                &mut conexao,
                b"ola!",
                prazo,
            ))
            .unwrap();
        let mut resposta = [0u8; 5];
        ler_exato_bloqueante(&runtime, &mut conexao, &mut resposta, prazo);
        assert_eq!(&resposta, b"tchau");
        let mut extra = [0u8; 2];
        ler_exato_bloqueante(&runtime, &mut conexao, &mut extra, prazo);
        assert_eq!(&extra, b"ok");
        let mut fim = [0u8; 1];
        assert_eq!(
            runtime
                .bloquear(Transporte::ler_com_timeout(&mut conexao, &mut fim, prazo))
                .unwrap(),
            0
        );
    });
    let (conexao, par) = runtime.bloquear(listener.aceitar()).unwrap();
    let mut rede = ConexaoDeRede::nova(
        conexao,
        &perfil,
        Arc::new(RelogioTokio::novo()),
        metricas.clone(),
        runtime.clone(),
    )
    .unwrap();
    assert_eq!(rede.peer_addr().unwrap(), par);
    assert_eq!(rede.fase(), FaseSessao::Handshake);
    let mut buf = [0u8; 4];
    rede.ler_exato(&mut buf).unwrap();
    assert_eq!(&buf, b"ola!");
    rede.autenticar().unwrap();
    assert_eq!(rede.fase(), FaseSessao::Autenticada);
    rede.consumir_taxa().unwrap();
    rede.escrever(b"tchau").unwrap();
    let escritor = rede.escritor();
    escritor.escrever(b"ok").unwrap();
    rede.encerrar().unwrap();
    cliente.join().unwrap();
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_bytes_in_total 4"), "{texto}");
    assert!(texto.contains("wyd_net_bytes_out_total 7"), "{texto}");
}

#[test]
fn escritores_clonados_serializam_blocos_concorrentes() {
    let runtime = RuntimeTokio::novo().unwrap();
    let listener = runtime
        .bloquear(ListenerTokio::bind("127.0.0.1:0"))
        .unwrap();
    let endereco = listener.local_addr().unwrap();
    let cliente = std::thread::spawn(move || {
        let mut s = std::net::TcpStream::connect(endereco).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut recebido = Vec::new();
        let mut buf = [0u8; 1024];
        while recebido.len() < 8 * 1024 {
            let n = s.read(&mut buf).unwrap();
            assert!(n > 0, "EOF antes de completar os blocos");
            recebido.extend_from_slice(&buf[..n]);
        }
        recebido
    });
    let (conexao, _) = runtime.bloquear(listener.aceitar()).unwrap();
    let metricas = Arc::new(Metricas::novas());
    let rede = ConexaoDeRede::nova(
        conexao,
        &PerfilDeRede::medido(),
        Arc::new(RelogioTokio::novo()),
        metricas.clone(),
        runtime,
    )
    .unwrap();
    let escritor = rede.escritor();
    let mut threads = Vec::new();
    for byte in [0xAAu8, 0xBBu8] {
        let escritor = escritor.clone();
        threads.push(std::thread::spawn(move || {
            for _ in 0..4 {
                escritor.escrever(&vec![byte; 1024]).unwrap();
            }
        }));
    }
    for thread in threads {
        thread.join().unwrap();
    }
    let recebido = cliente.join().unwrap();
    assert_eq!(recebido.len(), 8 * 1024);
    let mut aa = 0;
    let mut bb = 0;
    for bloco in recebido.chunks(1024) {
        assert!(bloco.iter().all(|b| *b == bloco[0]), "bloco intercalado");
        match bloco[0] {
            0xAA => aa += 1,
            0xBB => bb += 1,
            outro => panic!("byte inesperado: {outro}"),
        }
    }
    assert_eq!((aa, bb), (4, 4));
    assert!(metricas.render().contains("wyd_net_bytes_out_total 8192"));
}

const ESPERA_DO_CLIENTE: Duration = Duration::from_secs(2);
const TETO_DA_ESCRITA: Duration = Duration::from_secs(1);

fn cenario_escrita_bloqueada() -> (
    ConexaoDeRede,
    Arc<Metricas>,
    std::sync::mpsc::Sender<()>,
    std::thread::JoinHandle<Vec<u8>>,
) {
    let runtime = RuntimeTokio::novo().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = listener.local_addr().unwrap();
    let (liberar, receber) = std::sync::mpsc::channel();
    let cliente = std::thread::spawn(move || {
        let mut s = std::net::TcpStream::connect(endereco).unwrap();
        s.set_read_timeout(Some(ESPERA_DO_CLIENTE)).unwrap();
        receber.recv_timeout(ESPERA_DO_CLIENTE).unwrap();
        let mut recebido = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            match s.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => recebido.extend_from_slice(&buf[..n]),
                Err(erro)
                    if matches!(
                        erro.kind(),
                        std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::BrokenPipe
                    ) =>
                {
                    break;
                }
                Err(erro) => panic!("leitura inesperada: {erro}"),
            }
        }
        recebido
    });
    let (stream, _) = listener.accept().unwrap();
    let perfil = PerfilDeRede {
        timeout_ocioso_ms: 50,
        ..PerfilDeRede::medido()
    };
    let metricas = Arc::new(Metricas::novas());
    let rede = runtime
        .conexao_de_std(
            stream,
            &perfil,
            Arc::new(RelogioTokio::novo()),
            metricas.clone(),
        )
        .unwrap();
    (rede, metricas, liberar, cliente)
}

#[test]
fn escrita_bloqueada_por_cliente_que_nao_le_estoura_e_fecha_socket() {
    let (rede, metricas, liberar, cliente) = cenario_escrita_bloqueada();
    let escritor = rede.escritor();
    let bloco = vec![0x5Au8; MAX_BLOCO];
    let mut enviados = 0u64;
    let inicio = Instant::now();
    let erro = loop {
        match escritor.escrever_com_limite(&bloco, Duration::from_secs(30)) {
            Ok(()) => enviados += 1,
            Err(erro) => break erro,
        }
        assert!(
            enviados < 512,
            "escrita não bloqueou com cliente sem leitura"
        );
    };
    let decorrido = inicio.elapsed();
    assert!(
        decorrido < TETO_DA_ESCRITA,
        "escrita bloqueada demorou {decorrido:?} (prazo do perfil: 50 ms)"
    );
    assert!(
        matches!(
            erro,
            Erro::Timeout {
                operacao: "escrita"
            }
        ),
        "erro: {erro:?}"
    );
    assert!(
        escritor.escrever(b"depois").is_err(),
        "erro não pode ser engolido"
    );
    let texto = metricas.render();
    assert!(
        texto.contains(&format!(
            "wyd_net_bytes_out_total {}",
            enviados * MAX_BLOCO as u64
        )),
        "{texto}"
    );
    assert!(texto.contains("wyd_net_timeouts_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_errors_total 1"), "{texto}");
    liberar.send(()).unwrap();
    let recebido = cliente.join().unwrap();
    assert!(recebido.len() <= (enviados as usize + 1) * MAX_BLOCO);
    assert!(
        recebido.iter().all(|byte| *byte == 0x5A),
        "bytes após o timeout ou lixo no fluxo"
    );
}

#[test]
fn fachada_sincrona_escreve_com_prazo_e_falha_sem_engolir_erro() {
    let (mut rede, metricas, liberar, cliente) = cenario_escrita_bloqueada();
    let bloco = vec![0x5Au8; MAX_BLOCO];
    let mut enviados = 0u64;
    let inicio = Instant::now();
    let erro = loop {
        match rede.escrever(&bloco) {
            Ok(()) => enviados += 1,
            Err(erro) => break erro,
        }
        assert!(
            enviados < 512,
            "escrita não bloqueou com cliente sem leitura"
        );
    };
    let decorrido = inicio.elapsed();
    assert!(
        decorrido < TETO_DA_ESCRITA,
        "escrita bloqueada demorou {decorrido:?} (prazo do perfil: 50 ms)"
    );
    assert!(
        matches!(
            erro,
            Erro::Timeout {
                operacao: "escrita"
            }
        ),
        "erro: {erro:?}"
    );
    assert!(
        rede.escrever(b"depois").is_err(),
        "erro não pode ser engolido"
    );
    let texto = metricas.render();
    assert!(
        texto.contains(&format!(
            "wyd_net_bytes_out_total {}",
            enviados * MAX_BLOCO as u64
        )),
        "{texto}"
    );
    assert!(texto.contains("wyd_net_timeouts_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_errors_total 1"), "{texto}");
    liberar.send(()).unwrap();
    let recebido = cliente.join().unwrap();
    assert!(recebido.len() <= (enviados as usize + 1) * MAX_BLOCO);
    assert!(
        recebido.iter().all(|byte| *byte == 0x5A),
        "bytes após o timeout ou lixo no fluxo"
    );
}

#[tokio::test]
async fn sessao_escrevendo_para_cliente_que_nao_le_respeita_prazo_do_perfil() {
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let (liberar, receber) = std::sync::mpsc::channel();
    let cliente = std::thread::spawn(move || {
        let mut s = std::net::TcpStream::connect(endereco).unwrap();
        s.set_read_timeout(Some(ESPERA_DO_CLIENTE)).unwrap();
        receber.recv_timeout(ESPERA_DO_CLIENTE).unwrap();
        let mut recebido = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            match s.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => recebido.extend_from_slice(&buf[..n]),
                Err(erro)
                    if matches!(
                        erro.kind(),
                        std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::BrokenPipe
                    ) =>
                {
                    break;
                }
                Err(erro) => panic!("leitura inesperada: {erro}"),
            }
        }
        recebido
    });
    let (conexao, _) = listener.aceitar().await.unwrap();
    let perfil = PerfilDeRede {
        timeout_handshake_ms: 5_000,
        timeout_ocioso_ms: 50,
        ..PerfilDeRede::medido()
    };
    let metricas = Arc::new(Metricas::novas());
    let mut sessao = SessaoDeRede::nova(
        conexao,
        &perfil,
        Arc::new(RelogioTokio::novo()),
        metricas.clone(),
    )
    .unwrap();
    sessao.autenticar().unwrap();
    let bloco = vec![0x5Au8; MAX_BLOCO];
    let mut enviados = 0u64;
    let inicio = Instant::now();
    let erro = loop {
        match sessao.escrever(&bloco).await {
            Ok(()) => enviados += 1,
            Err(erro) => break erro,
        }
        assert!(
            enviados < 512,
            "escrita não bloqueou com cliente sem leitura"
        );
    };
    let decorrido = inicio.elapsed();
    assert!(
        decorrido < TETO_DA_ESCRITA,
        "escrita bloqueada demorou {decorrido:?} (prazo ocioso: 50 ms)"
    );
    assert!(
        matches!(
            erro,
            Erro::Recusa {
                motivo: MotivoDeRecusa::TimeoutIdle,
                maximo: 50
            }
        ),
        "erro: {erro:?}"
    );
    let texto = metricas.render();
    assert!(
        texto.contains(&format!(
            "wyd_net_bytes_out_total {}",
            enviados * MAX_BLOCO as u64
        )),
        "{texto}"
    );
    assert!(texto.contains("wyd_net_timeouts_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_errors_total 1"), "{texto}");
    assert!(
        texto.contains("wyd_net_rejections_by_reason_total{reason=\"TimeoutIdle\"} 1"),
        "{texto}"
    );
    assert!(
        sessao.escrever(b"depois").await.is_err(),
        "erro não pode ser engolido"
    );
    liberar.send(()).unwrap();
    let recebido = cliente.join().unwrap();
    assert!(recebido.len() <= (enviados as usize + 1) * MAX_BLOCO);
    assert!(
        recebido.iter().all(|byte| *byte == 0x5A),
        "bytes após o timeout ou lixo no fluxo"
    );
}

#[tokio::test]
async fn conexao_tokio_escrevendo_para_cliente_que_nao_le_respeita_prazo() {
    let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let (liberar, receber) = std::sync::mpsc::channel();
    let cliente = std::thread::spawn(move || {
        let mut s = std::net::TcpStream::connect(endereco).unwrap();
        s.set_read_timeout(Some(ESPERA_DO_CLIENTE)).unwrap();
        receber.recv_timeout(ESPERA_DO_CLIENTE).unwrap();
        let mut recebido = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            match s.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => recebido.extend_from_slice(&buf[..n]),
                Err(erro)
                    if matches!(
                        erro.kind(),
                        std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::BrokenPipe
                    ) =>
                {
                    break;
                }
                Err(erro) => panic!("leitura inesperada: {erro}"),
            }
        }
        recebido
    });
    let (mut conexao, _) = listener.aceitar().await.unwrap();
    let perfil = PerfilDeRede {
        timeout_ocioso_ms: 50,
        ..PerfilDeRede::medido()
    };
    let prazo = Duration::from_millis(perfil.timeout_ocioso_ms);
    let bloco = vec![0x5Au8; MAX_BLOCO];
    let mut enviados = 0u64;
    let inicio = Instant::now();
    let erro = loop {
        match conexao.escrever(&bloco, prazo).await {
            Ok(()) => enviados += 1,
            Err(erro) => break erro,
        }
        assert!(
            enviados < 512,
            "escrita não bloqueou com cliente sem leitura"
        );
    };
    let decorrido = inicio.elapsed();
    assert!(
        decorrido < TETO_DA_ESCRITA,
        "escrita bloqueada demorou {decorrido:?} (prazo do perfil: 50 ms)"
    );
    assert!(
        matches!(
            erro,
            Erro::Timeout {
                operacao: "escrita"
            }
        ),
        "erro: {erro:?}"
    );
    assert!(
        conexao.escrever(b"depois", prazo).await.is_err(),
        "erro não pode ser engolido"
    );
    liberar.send(()).unwrap();
    let recebido = cliente.join().unwrap();
    assert!(recebido.len() <= (enviados as usize + 1) * MAX_BLOCO);
    assert!(
        recebido.iter().all(|byte| *byte == 0x5A),
        "bytes após o timeout ou lixo no fluxo"
    );
}

#[test]
fn ler_exato_com_eof_prematuro_retorna_erro_sem_lixo() {
    let runtime = RuntimeTokio::novo().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = listener.local_addr().unwrap();
    let cliente = std::thread::spawn(move || {
        let runtime = RuntimeTokio::novo().unwrap();
        let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
        let mut conexao = runtime
            .bloquear(conectar_com_prazo(endereco, prazo))
            .unwrap();
        runtime
            .bloquear(Transporte::escrever_com_timeout(
                &mut conexao,
                b"abc",
                prazo,
            ))
            .unwrap();
    });
    let (stream, _) = listener.accept().unwrap();
    let perfil = PerfilDeRede {
        timeout_handshake_ms: 200,
        ..PerfilDeRede::medido()
    };
    let mut rede = runtime
        .conexao_de_std(
            stream,
            &perfil,
            Arc::new(RelogioTokio::novo()),
            Arc::new(Metricas::novas()),
        )
        .unwrap();
    let mut buf = [0xFFu8; 8];
    let erro = rede
        .ler_exato(&mut buf)
        .expect_err("EOF prematuro deve falhar");
    assert!(
        matches!(erro, Erro::Io(ref erro) if erro.kind() == std::io::ErrorKind::UnexpectedEof),
        "erro: {erro:?}"
    );
    assert_eq!(&buf[..3], b"abc");
    assert!(
        buf[3..].iter().all(|byte| *byte == 0xFF),
        "buffer recebeu lixo"
    );
    cliente.join().unwrap();
}

#[test]
fn ler_com_prazo_expirado_nao_conta_recusa_de_perfil() {
    let runtime = RuntimeTokio::novo().unwrap();
    let listener = runtime
        .bloquear(ListenerTokio::bind("127.0.0.1:0"))
        .unwrap();
    let endereco = listener.local_addr().unwrap();
    let _cliente = std::net::TcpStream::connect(endereco).unwrap();
    let (conexao, _) = runtime.bloquear(listener.aceitar()).unwrap();
    let metricas = Arc::new(Metricas::novas());
    let mut rede = ConexaoDeRede::nova(
        conexao,
        &PerfilDeRede::medido(),
        Arc::new(RelogioTokio::novo()),
        metricas.clone(),
        runtime,
    )
    .unwrap();
    let mut buf = [0u8; 1];
    let erro = rede
        .ler_com_prazo(&mut buf, Duration::from_millis(20))
        .unwrap_err();
    assert!(matches!(erro, Erro::Timeout { .. }), "erro: {erro:?}");
    assert_eq!(
        metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutHandshake),
        0
    );
    assert!(!metricas.render().contains("wyd_net_rejections_total 1"));
}

#[test]
fn encerrar_pelo_escritor_acorda_leitura_bloqueada() {
    let runtime = RuntimeTokio::novo().unwrap();
    let listener = runtime
        .bloquear(ListenerTokio::bind("127.0.0.1:0"))
        .unwrap();
    let endereco = listener.local_addr().unwrap();
    let _cliente = std::net::TcpStream::connect(endereco).unwrap();
    let (conexao, _) = runtime.bloquear(listener.aceitar()).unwrap();
    let mut rede = ConexaoDeRede::nova(
        conexao,
        &PerfilDeRede::medido(),
        Arc::new(RelogioTokio::novo()),
        Arc::new(Metricas::novas()),
        runtime,
    )
    .unwrap();
    let escritor = rede.escritor();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = [0u8; 4];
        let _ = tx.send(rede.ler(&mut buf));
    });
    escritor.encerrar().unwrap();
    match rx
        .recv_timeout(Duration::from_secs(5))
        .expect("leitura acordou no desligamento")
    {
        Ok(0) => {}
        Err(Erro::Io(_)) => {}
        outro => panic!("leitura deveria terminar no desligamento, veio {outro:?}"),
    }
}
