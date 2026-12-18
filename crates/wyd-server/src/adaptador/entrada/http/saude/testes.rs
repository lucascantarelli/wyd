use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::*;

struct SondaFalsa {
    banco: AtomicBool,
    tick: AtomicBool,
}

impl SondaFalsa {
    fn nova(banco: bool, tick: bool) -> Self {
        Self {
            banco: AtomicBool::new(banco),
            tick: AtomicBool::new(tick),
        }
    }
}

impl SondaDeProntidao for SondaFalsa {
    fn banco_alcancavel(&self) -> bool {
        self.banco.load(Ordering::SeqCst)
    }

    fn tick_rodando(&self) -> bool {
        self.tick.load(Ordering::SeqCst)
    }
}

#[test]
fn health_responde_200() {
    let resposta = avaliar("GET /health HTTP/1.1", false, &[]);
    assert_eq!(resposta.status, 200);
    assert_eq!(resposta.corpo, "{\"ok\":true}");
}

#[test]
fn ready_depende_do_estado() {
    assert_eq!(avaliar("GET /ready HTTP/1.1", true, &[]).status, 200);
    assert_eq!(avaliar("GET /ready HTTP/1.1", false, &[]).status, 503);
}

#[test]
fn prontidao_exige_todas_as_partes() {
    let prontidao = Prontidao::nova(2);
    assert!(!prontidao.esta_pronta());
    prontidao.marcar();
    assert!(!prontidao.esta_pronta());
    prontidao.marcar();
    assert!(prontidao.esta_pronta());
}

#[test]
fn prontidao_sem_partes_esperadas_ja_esta_pronta() {
    assert!(Prontidao::nova(0).esta_pronta());
}

#[test]
fn ready_exige_banco_e_tick_verdadeiros_na_sonda() {
    let sonda = Arc::new(SondaFalsa::nova(false, true));
    let prontidao = Prontidao::com_sonda(0, Arc::clone(&sonda) as Arc<dyn SondaDeProntidao>);
    assert!(!prontidao.esta_pronta(), "banco indisponível reprova");
    sonda.banco.store(true, Ordering::SeqCst);
    assert!(prontidao.esta_pronta());
    sonda.tick.store(false, Ordering::SeqCst);
    assert!(!prontidao.esta_pronta(), "tick parado reprova");
    sonda.tick.store(true, Ordering::SeqCst);
    let com_listener = Prontidao::com_sonda(1, Arc::clone(&sonda) as Arc<dyn SondaDeProntidao>);
    assert!(!com_listener.esta_pronta(), "listener pendente reprova");
    com_listener.marcar();
    assert!(com_listener.esta_pronta());
}

#[test]
fn rota_desconhecida_e_metodo_invalido() {
    assert_eq!(avaliar("GET /admin HTTP/1.1", true, &[]).status, 404);
    assert_eq!(avaliar("POST /health HTTP/1.1", true, &[]).status, 405);
}

#[test]
fn status_ok_reconhece_somente_200() {
    assert!(status_ok("HTTP/1.1 200 OK\r\n"));
    assert!(!status_ok("HTTP/1.1 503 Service Unavailable\r\n"));
    assert!(!status_ok(""));
}

#[test]
fn wire_tem_cabecalho_e_tamanho() {
    let wire = avaliar("GET /health HTTP/1.1", true, &[]).para_wire();
    assert!(wire.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(wire.contains("Content-Length: 11\r\n"));
    assert!(wire.ends_with("{\"ok\":true}"));
}

#[test]
fn sonda_local_troca_bind_de_todas_as_interfaces() {
    assert_eq!(alvo_sonda("0.0.0.0:7101"), "127.0.0.1:7101");
    assert_eq!(alvo_sonda("[::]:7102"), "127.0.0.1:7102");
    assert_eq!(alvo_sonda("127.0.0.2:7102"), "127.0.0.2:7102");
}

#[test]
fn sonda_ready_consulta_ready_e_reprova_503() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço").to_string();
    let servidor = std::thread::spawn(move || {
        let runtime = wyd_net::adaptador::tokio::RuntimeTokio::novo().expect("runtime");
        let listener = runtime.listener_de_std(listener).expect("listener");
        let prazo = std::time::Duration::from_millis(
            wyd_net::modelo::perfil::PerfilDeRede::medido().timeout_ocioso_ms,
        );
        runtime.bloquear(async move {
            use wyd_net::porta::transporte::Transporte;
            let (mut conexao, _) = listener.aceitar().await.expect("conexão");
            let mut pedido = Vec::new();
            let mut bloco = [0u8; 128];
            while !pedido.contains(&b'\n') {
                let lidos = Transporte::ler_com_timeout(&mut conexao, &mut bloco, prazo)
                    .await
                    .expect("pedido");
                assert!(lidos > 0, "EOF antes do pedido");
                pedido.extend_from_slice(&bloco[..lidos]);
            }
            let texto = String::from_utf8_lossy(&pedido);
            assert!(texto.starts_with("GET /ready"), "pedido: {texto}");
            Transporte::escrever_com_timeout(
                &mut conexao,
                b"HTTP/1.1 503 Service Unavailable\r\n\r\n",
                prazo,
            )
            .await
            .expect("resposta");
        });
    });
    assert!(!sondar_prontidao(&endereco).expect("conexão aceita"));
    servidor.join().expect("thread da sonda");
}
