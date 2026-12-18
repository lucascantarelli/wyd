//! Integração da camada de rede (`N3`): admissão, taxa, timeouts e drenagem.
//!
//! Usa dublê de [`Transporte`] e relógio controlado para provar a recusa pelo motivo
//! correto sem `sleep`; o adaptador Tokio é provado contra a mesma porta.

use std::collections::VecDeque;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::net::TcpStream;
use wyd_net::aplicacao::aceitar_conexao::ControleDeConexoes;
use wyd_net::aplicacao::drenar_saida;
use wyd_net::aplicacao::manter_sessao::{FaseSessao, SessaoDeRede};
use wyd_net::backpressure::FilaSaida;
use wyd_net::error::{Erro, MotivoDeRecusa};
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_net::observability::Metricas;
use wyd_net::porta::relogio::Relogio;
use wyd_net::porta::transporte::Transporte;
use wyd_net::transport::{Conexao, Listener};

#[derive(Debug, Clone)]
enum Leitura {
    Dados(Vec<u8>),
    Fim,
    Timeout,
}

#[derive(Debug)]
struct TransporteFalso {
    leituras: Arc<Mutex<VecDeque<Leitura>>>,
    escritos: Arc<Mutex<Vec<Vec<u8>>>>,
    prazos_escrita: Arc<Mutex<Vec<Duration>>>,
}

impl TransporteFalso {
    fn novo(leituras: Vec<Leitura>) -> Self {
        Self {
            leituras: Arc::new(Mutex::new(leituras.into())),
            escritos: Arc::new(Mutex::new(Vec::new())),
            prazos_escrita: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn escritos(&self) -> Arc<Mutex<Vec<Vec<u8>>>> {
        Arc::clone(&self.escritos)
    }

    fn prazos_escrita(&self) -> Arc<Mutex<Vec<Duration>>> {
        Arc::clone(&self.prazos_escrita)
    }

    fn proxima(&mut self, destino: &mut [u8]) -> Result<usize, Erro> {
        let leitura = self
            .leituras
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(Leitura::Fim);
        match leitura {
            Leitura::Dados(bytes) => {
                let n = bytes.len().min(destino.len());
                destino[..n].copy_from_slice(&bytes[..n]);
                Ok(n)
            }
            Leitura::Fim => Ok(0),
            Leitura::Timeout => Err(Erro::Timeout {
                operacao: "leitura",
            }),
        }
    }
}

impl Transporte for TransporteFalso {
    fn ler<'a>(
        &'a mut self,
        destino: &'a mut [u8],
    ) -> impl std::future::Future<Output = Result<usize, Erro>> + Send + 'a {
        let resultado = self.proxima(destino);
        std::future::ready(resultado)
    }

    fn escrever_com_timeout<'a>(
        &'a mut self,
        dados: &'a [u8],
        prazo: Duration,
    ) -> impl std::future::Future<Output = Result<(), Erro>> + Send + 'a {
        self.escritos.lock().unwrap().push(dados.to_vec());
        self.prazos_escrita.lock().unwrap().push(prazo);
        std::future::ready(Ok(()))
    }

    fn encerrar(&mut self) -> impl std::future::Future<Output = Result<(), Erro>> + Send + '_ {
        std::future::ready(Ok(()))
    }

    fn ler_com_timeout<'a>(
        &'a mut self,
        destino: &'a mut [u8],
        _prazo: Duration,
    ) -> impl std::future::Future<Output = Result<usize, Erro>> + Send + 'a {
        let resultado = self.proxima(destino);
        std::future::ready(resultado)
    }
}

#[derive(Debug)]
struct TransporteQueEstouraEscrita;

impl Transporte for TransporteQueEstouraEscrita {
    fn ler<'a>(
        &'a mut self,
        _destino: &'a mut [u8],
    ) -> impl std::future::Future<Output = Result<usize, Erro>> + Send + 'a {
        std::future::ready(Ok(0))
    }

    fn escrever_com_timeout<'a>(
        &'a mut self,
        _dados: &'a [u8],
        _prazo: Duration,
    ) -> impl std::future::Future<Output = Result<(), Erro>> + Send + 'a {
        std::future::ready(Err(Erro::Timeout {
            operacao: "escrita",
        }))
    }

    fn encerrar(&mut self) -> impl std::future::Future<Output = Result<(), Erro>> + Send + '_ {
        std::future::ready(Ok(()))
    }

    fn ler_com_timeout<'a>(
        &'a mut self,
        _destino: &'a mut [u8],
        _prazo: Duration,
    ) -> impl std::future::Future<Output = Result<usize, Erro>> + Send + 'a {
        std::future::ready(Ok(0))
    }
}

#[derive(Debug, Clone)]
struct RelogioFalso {
    agora: Arc<AtomicU64>,
}

impl RelogioFalso {
    fn novo(ms: u64) -> Self {
        Self {
            agora: Arc::new(AtomicU64::new(ms)),
        }
    }

    fn avancar(&self, ms: u64) {
        self.agora.fetch_add(ms, Ordering::SeqCst);
    }
}

impl Relogio for RelogioFalso {
    fn agora_ms(&self) -> u64 {
        self.agora.load(Ordering::SeqCst)
    }
}

fn ip(texto: &str) -> IpAddr {
    texto.parse().unwrap()
}

#[test]
fn admissao_separa_teto_por_ip_e_capacidade_do_shard() {
    let metricas = Arc::new(Metricas::novas());
    let perfil = PerfilDeRede {
        max_conexoes_por_ip: 2,
        max_conexoes_por_shard: 3,
        ..PerfilDeRede::medido()
    };
    let controle = ControleDeConexoes::novo(&perfil, metricas.clone()).unwrap();
    let _a = controle.abrir(ip("127.0.0.1")).unwrap();
    let _b = controle.abrir(ip("127.0.0.1")).unwrap();
    let erro = controle
        .abrir(ip("127.0.0.1"))
        .expect_err("teto por IP esgotado");
    assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TooManyPerIp));
    let _c = controle.abrir(ip("127.0.0.2")).unwrap();
    let erro = controle
        .abrir(ip("127.0.0.3"))
        .expect_err("capacidade do shard esgotada");
    assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TooManyTotal));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 1);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 1);
    assert!(metricas
        .render()
        .contains("wyd_net_rejections_by_reason_total{reason=\"TooManyTotal\"} 1"));
}

#[tokio::test]
async fn handshake_estourado_recusa_com_timeout_handshake() {
    let metricas = Arc::new(Metricas::novas());
    let relogio = RelogioFalso::novo(0);
    let transporte = TransporteFalso::novo(vec![Leitura::Timeout]);
    let mut sessao = SessaoDeRede::nova(
        transporte,
        &PerfilDeRede::medido(),
        Arc::new(relogio.clone()),
        metricas.clone(),
    )
    .unwrap();
    let mut buf = [0u8; 8];
    let erro = sessao.ler(&mut buf).await.expect_err("timeout");
    assert!(matches!(
        erro,
        Erro::Recusa {
            motivo: MotivoDeRecusa::TimeoutHandshake,
            maximo: 10_000
        }
    ));
    assert_eq!(
        metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutHandshake),
        1
    );
    relogio.avancar(10_000);
    let erro = sessao.ler(&mut buf).await.expect_err("prazo expirado");
    assert_eq!(erro.motivo(), Some(MotivoDeRecusa::TimeoutHandshake));
    assert_eq!(sessao.fase(), FaseSessao::Handshake);
}

#[tokio::test]
async fn bytes_no_handshake_nao_renovam_o_prazo_handshake() {
    let metricas = Arc::new(Metricas::novas());
    let relogio = RelogioFalso::novo(0);
    let transporte = TransporteFalso::novo(vec![
        Leitura::Dados(b"ab".to_vec()),
        Leitura::Dados(b"cd".to_vec()),
    ]);
    let mut sessao = SessaoDeRede::nova(
        transporte,
        &PerfilDeRede::medido(),
        Arc::new(relogio.clone()),
        metricas.clone(),
    )
    .unwrap();
    let mut buf = [0u8; 8];
    assert_eq!(sessao.ler(&mut buf).await.unwrap(), 2);
    relogio.avancar(6_000);
    assert_eq!(sessao.ler(&mut buf).await.unwrap(), 2);
    relogio.avancar(5_000);
    let erro = sessao
        .ler(&mut buf)
        .await
        .expect_err("handshake total vencido");
    assert!(matches!(
        erro,
        Erro::Recusa {
            motivo: MotivoDeRecusa::TimeoutHandshake,
            maximo: 10_000
        }
    ));
    assert_eq!(
        metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutHandshake),
        1
    );
}

#[tokio::test]
async fn sessao_autenticada_ociosa_recusa_com_timeout_idle() {
    let metricas = Arc::new(Metricas::novas());
    let relogio = RelogioFalso::novo(0);
    let transporte = TransporteFalso::novo(vec![Leitura::Dados(b"ok".to_vec())]);
    let mut sessao = SessaoDeRede::nova(
        transporte,
        &PerfilDeRede::medido(),
        Arc::new(relogio.clone()),
        metricas.clone(),
    )
    .unwrap();
    let mut buf = [0u8; 8];
    assert_eq!(sessao.ler(&mut buf).await.unwrap(), 2);
    sessao.autenticar().unwrap();
    relogio.avancar(120_000);
    let erro = sessao.ler(&mut buf).await.expect_err("ociosidade");
    assert!(matches!(
        erro,
        Erro::Recusa {
            motivo: MotivoDeRecusa::TimeoutIdle,
            maximo: 120_000
        }
    ));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutIdle), 1);
}

#[tokio::test]
async fn escrita_da_sessao_usa_o_prazo_restante_do_perfil_e_renova_a_atividade() {
    let metricas = Arc::new(Metricas::novas());
    let relogio = RelogioFalso::novo(0);
    let perfil = PerfilDeRede {
        timeout_ocioso_ms: 100,
        ..PerfilDeRede::medido()
    };
    let transporte = TransporteFalso::novo(Vec::new());
    let escritos = transporte.escritos();
    let prazos = transporte.prazos_escrita();
    let mut sessao = SessaoDeRede::nova(
        transporte,
        &perfil,
        Arc::new(relogio.clone()),
        metricas.clone(),
    )
    .unwrap();
    sessao.autenticar().unwrap();
    relogio.avancar(40);
    sessao.escrever(b"a").await.unwrap();
    relogio.avancar(50);
    sessao.escrever(b"b").await.unwrap();
    relogio.avancar(100);
    let erro = sessao.escrever(b"c").await.expect_err("ociosidade vencida");
    assert!(matches!(
        erro,
        Erro::Recusa {
            motivo: MotivoDeRecusa::TimeoutIdle,
            maximo: 100
        }
    ));
    assert_eq!(
        *prazos.lock().unwrap(),
        vec![Duration::from_millis(60), Duration::from_millis(50)]
    );
    assert_eq!(
        *escritos.lock().unwrap(),
        vec![b"a".to_vec(), b"b".to_vec()]
    );
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutIdle), 1);
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_bytes_out_total 2"), "{texto}");
    assert!(texto.contains("wyd_net_timeouts_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_errors_total 1"), "{texto}");
}

#[tokio::test]
async fn escrita_no_handshake_usa_prazo_restante_e_traduz_timeout_handshake() {
    let metricas = Arc::new(Metricas::novas());
    let relogio = RelogioFalso::novo(0);
    let perfil = PerfilDeRede {
        timeout_handshake_ms: 100,
        timeout_ocioso_ms: 500,
        ..PerfilDeRede::medido()
    };
    let transporte = TransporteFalso::novo(Vec::new());
    let escritos = transporte.escritos();
    let prazos = transporte.prazos_escrita();
    let mut sessao = SessaoDeRede::nova(
        transporte,
        &perfil,
        Arc::new(relogio.clone()),
        metricas.clone(),
    )
    .unwrap();
    relogio.avancar(40);
    sessao.escrever(b"a").await.unwrap();
    assert_eq!(sessao.fase(), FaseSessao::Handshake);
    assert_eq!(*prazos.lock().unwrap(), vec![Duration::from_millis(60)]);
    relogio.avancar(60);
    let erro = sessao.escrever(b"b").await.expect_err("handshake vencido");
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
    assert_eq!(*escritos.lock().unwrap(), vec![b"a".to_vec()]);
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_bytes_out_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_timeouts_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_errors_total 1"), "{texto}");
    assert!(
        texto.contains("wyd_net_rejections_by_reason_total{reason=\"TimeoutHandshake\"} 1"),
        "{texto}"
    );
}

#[tokio::test]
async fn escrita_da_sessao_traduz_timeout_da_porta_para_recusa_da_fase() {
    let metricas = Arc::new(Metricas::novas());
    let relogio = RelogioFalso::novo(0);
    let perfil = PerfilDeRede {
        timeout_ocioso_ms: 100,
        ..PerfilDeRede::medido()
    };
    let mut sessao = SessaoDeRede::nova(
        TransporteQueEstouraEscrita,
        &perfil,
        Arc::new(relogio),
        metricas.clone(),
    )
    .unwrap();
    sessao.autenticar().unwrap();
    let erro = sessao
        .escrever(b"x")
        .await
        .expect_err("timeout na porta de escrita");
    assert!(matches!(
        erro,
        Erro::Recusa {
            motivo: MotivoDeRecusa::TimeoutIdle,
            maximo: 100
        }
    ));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TimeoutIdle), 1);
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_timeouts_total 1"), "{texto}");
    assert!(texto.contains("wyd_net_errors_total 1"), "{texto}");
}

#[tokio::test]
async fn taxa_excedida_recusa_com_rate_limited() {
    let metricas = Arc::new(Metricas::novas());
    let relogio = RelogioFalso::novo(0);
    let perfil = PerfilDeRede {
        taxa_por_segundo: 1,
        rajada: 1,
        ..PerfilDeRede::medido()
    };
    let mut sessao = SessaoDeRede::nova(
        TransporteFalso::novo(Vec::new()),
        &perfil,
        Arc::new(relogio.clone()),
        metricas.clone(),
    )
    .unwrap();
    sessao.consumir_taxa().unwrap();
    let erro = sessao.consumir_taxa().expect_err("taxa esgotada");
    assert!(matches!(
        erro,
        Erro::Recusa {
            motivo: MotivoDeRecusa::RateLimited,
            maximo: 1
        }
    ));
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::RateLimited), 1);
    relogio.avancar(1_000);
    sessao.consumir_taxa().unwrap();
}

#[tokio::test]
async fn drenar_saida_escreve_em_ordem_e_respeita_a_fila_cheia() {
    let metricas = Metricas::novas();
    let fila = FilaSaida::nova(1).unwrap();
    let mut transporte = TransporteFalso::novo(Vec::new());
    let escritos = transporte.escritos();
    let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
    drenar_saida::enviar(&mut transporte, &fila, b"um", &metricas, prazo)
        .await
        .unwrap();
    assert_eq!(*escritos.lock().unwrap(), vec![b"um".to_vec()]);
    fila.enviar().unwrap();
    let erro = drenar_saida::enviar(&mut transporte, &fila, b"cheio", &metricas, prazo)
        .await
        .expect_err("fila cheia");
    assert!(matches!(erro, Erro::FilaCheia { maximo: 1 }));
    let drenados = drenar_saida::drenar(
        &mut transporte,
        &fila,
        &[b"dois".as_slice(), b"tres".as_slice()],
        &metricas,
        prazo,
    )
    .await
    .unwrap();
    assert_eq!(drenados, 1);
    assert_eq!(fila.pendentes(), 0);
    assert!(metricas.render().contains("wyd_net_bytes_out_total 6"));
}

#[tokio::test]
async fn conexao_tokio_cumpre_a_porta_de_transporte() {
    let listener = Listener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let cliente = tokio::spawn(async move {
        let mut conexao = Conexao::nova(TcpStream::connect(endereco).await.unwrap()).unwrap();
        let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
        Transporte::escrever_com_timeout(&mut conexao, b"porta", prazo)
            .await
            .unwrap();
        Transporte::encerrar(&mut conexao).await.unwrap();
    });
    let mut servidor = listener.accept().await.unwrap();
    let mut buf = [0u8; 16];
    let n = Transporte::ler(&mut servidor, &mut buf).await.unwrap();
    assert_eq!(&buf[..n], b"porta");
    cliente.await.unwrap();
}
