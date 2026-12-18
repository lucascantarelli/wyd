//! Integração do transporte: framing local, limites, backpressure e métricas.

use std::net::IpAddr;
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::sync::oneshot;
use wyd_net::backpressure::FilaSaida;
use wyd_net::error::{Erro, MotivoDeRecusa};
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_net::observability::Metricas;
use wyd_net::rate_limit::{ConexoesPorIp, LimiteTaxa};
use wyd_net::session::Registro;
use wyd_net::transport::{Conexao, Listener};
use wyd_net::validation::{enquadrar, ler_quadro, log_descarte, MAX_QUADRO};

fn ip() -> IpAddr {
    "127.0.0.1".parse().unwrap()
}

#[test]
fn quadro_valido_atravessa_e_resto_e_preservado() {
    let mut bytes = enquadrar(3, b"corpo").unwrap();
    bytes.extend_from_slice(&enquadrar(4, b"x").unwrap());
    let (primeiro, resto) = ler_quadro(&bytes).unwrap();
    assert_eq!(primeiro.tipo, 3);
    assert_eq!(primeiro.corpo, b"corpo");
    let (segundo, vazio) = ler_quadro(resto).unwrap();
    assert_eq!(segundo.tipo, 4);
    assert!(vazio.is_empty());
}

#[test]
fn corpo_acima_do_teto_reprova_no_enquadramento() {
    let grande = vec![0u8; MAX_QUADRO + 1];
    assert!(matches!(
        enquadrar(1, &grande),
        Err(Erro::AcimaDoLimite { .. })
    ));
}

#[test]
fn descarte_loga_metadados_sem_corpo() {
    let erro = Erro::PacoteMalformado {
        motivo: "corpo_truncado",
    };
    let linha = log_descarte(&erro, 12);
    assert_eq!(
        linha,
        "event=frame_descartado motivo=corpo_truncado bytes=12"
    );
}

#[test]
fn taxa_recusa_terceiro_evento_no_mesmo_instante() {
    let mut limite = LimiteTaxa::novo(1, 2).unwrap();
    assert!(limite.permitir(0));
    assert!(limite.permitir(0));
    assert!(!limite.permitir(0));
    assert!(limite.permitir(1_000));
}

#[test]
fn teto_por_ip_e_backpressure_sao_explicitos() {
    let mut conexoes = ConexoesPorIp::novo(1).unwrap();
    conexoes.abrir(ip()).unwrap();
    assert!(matches!(
        conexoes.abrir(ip()),
        Err(Erro::Recusa {
            motivo: MotivoDeRecusa::TooManyPerIp,
            ..
        })
    ));
    conexoes.fechar(ip());

    let fila = FilaSaida::nova(1).unwrap();
    fila.enviar().unwrap();
    assert!(matches!(fila.enviar(), Err(Erro::FilaCheia { .. })));
}

#[test]
fn metricas_renderizam_contadores_sem_payload() {
    let metricas = Metricas::novas();
    metricas.conexao_aberta();
    metricas.bytes_entrada(4);
    metricas.bytes_saida(8);
    metricas.erro();
    metricas.timeout();
    metricas.recusa(MotivoDeRecusa::TooManyPerIp);
    metricas.malformado();
    let texto = metricas.render();
    assert!(texto.contains("wyd_net_rejections_by_reason_total{reason=\"TooManyPerIp\"} 1"));
    assert!(texto.contains("wyd_net_connections_open 1"));
    assert!(texto.contains("wyd_net_bytes_in_total 4"));
    assert!(texto.contains("wyd_net_malformed_frames_total 1"));
    assert!(!texto.contains("corpo"));
}

#[tokio::test]
async fn duas_conexoes_concorrentes_da_mesma_conta_nao_coexistem() {
    let registro = Registro::novo();
    let (primeira, segunda) = tokio::join!(registro.abrir(42), registro.abrir(42));
    let mut viva = None;
    let mut recusas = 0;
    for resultado in [primeira, segunda] {
        match resultado {
            Ok(sessao) => viva = Some(sessao),
            Err(Erro::SessaoDuplicada) => recusas += 1,
            Err(outro) => panic!("erro inesperado: {outro}"),
        }
    }
    let viva = viva.expect("uma sessão viva");
    assert_eq!(recusas, 1);
    assert_eq!(registro.vivas().await, 1);
    registro.revogar(viva.id()).await.unwrap();
    assert_eq!(registro.vivas().await, 0);
}

#[tokio::test]
async fn leitura_sem_dados_expira_com_timeout_tipado() {
    let listener = Listener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let (avisa, espera) = oneshot::channel();
    let cliente = tokio::spawn(async move {
        let conexao = Conexao::nova(TcpStream::connect(endereco).await.unwrap()).unwrap();
        espera.await.unwrap();
        drop(conexao);
    });
    let mut servidor = listener.accept().await.unwrap();
    let mut buf = [0u8; 16];
    let erro = servidor
        .ler_com_timeout(&mut buf, Duration::from_millis(50))
        .await
        .unwrap_err();
    assert!(matches!(
        erro,
        Erro::Timeout {
            operacao: "leitura"
        }
    ));
    avisa.send(()).unwrap();
    cliente.await.unwrap();
}

#[test]
fn fechar_preserva_itens_pendentes_e_drena() {
    let fila = FilaSaida::nova(2).unwrap();
    fila.enviar().unwrap();
    fila.enviar().unwrap();
    fila.fechar();
    assert!(matches!(fila.enviar(), Err(Erro::SessaoRevogada)));
    assert_eq!(fila.pendentes(), 2);
    assert_eq!(fila.drenar(1), 1);
    assert_eq!(fila.pendentes(), 1);
    assert_eq!(fila.drenar(5), 1);
    assert_eq!(fila.pendentes(), 0);
}

#[tokio::test]
async fn encerrar_entrega_eof_sem_perder_bytes() {
    let listener = Listener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let servidor = tokio::spawn(async move {
        let mut conexao = listener.accept().await.unwrap();
        let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
        conexao.escrever(b"fim", prazo).await.unwrap();
        conexao.encerrar().await.unwrap();
    });
    let mut cliente = Conexao::nova(TcpStream::connect(endereco).await.unwrap()).unwrap();
    let mut recebido = Vec::new();
    let mut buf = [0u8; 8];
    loop {
        let n = cliente.ler(&mut buf).await.unwrap();
        if n == 0 {
            break;
        }
        recebido.extend_from_slice(&buf[..n]);
    }
    assert_eq!(recebido, b"fim");
    servidor.await.unwrap();
}

#[test]
fn taxa_excedida_recusa_e_recarrega_no_tempo() {
    let mut limite = LimiteTaxa::novo(1, 1).unwrap();
    assert!(limite.permitir(0));
    assert!(!limite.permitir(0));
    assert_eq!(limite.fichas(), 0);
    assert!(limite.permitir(1_000));
    assert_eq!(limite.fichas(), 0);
    assert!(!limite.permitir(1_000));
}

#[test]
fn quadro_invalido_e_recusado_com_erro_tipado() {
    assert!(matches!(
        ler_quadro(&[0, 0, 0]),
        Err(Erro::PacoteMalformado {
            motivo: "cabecalho_incompleto"
        })
    ));
    let mut acima = ((MAX_QUADRO as u32) + 1).to_be_bytes().to_vec();
    acima.push(1);
    assert!(matches!(
        ler_quadro(&acima),
        Err(Erro::PacoteMalformado {
            motivo: "corpo_acima_do_teto"
        })
    ));
    let truncado = enquadrar(1, b"abc").unwrap();
    assert!(matches!(
        ler_quadro(&truncado[..6]),
        Err(Erro::PacoteMalformado {
            motivo: "corpo_truncado"
        })
    ));
    let erro = Erro::PacoteMalformado {
        motivo: "corpo_truncado",
    };
    assert_eq!(
        log_descarte(&erro, 6),
        "event=frame_descartado motivo=corpo_truncado bytes=6"
    );
}
