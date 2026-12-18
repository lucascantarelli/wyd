//! Carga de loopback medindo P95 de conexão + escrita (`WYDNET-F2`).
//!
//! O teste usa o transporte real, não uma simulação: 32 clientes concorrentes abrem
//! socket, escrevem um bloco e fecham. O limite de 2 s é um teto de segurança do teste;
//! o perfil medido de `LNET-01` está em `modelo::perfil::PerfilDeRede::medido`.

use std::time::{Duration, Instant};

use tokio::net::TcpStream;
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_net::transport::{Conexao, Listener};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn p95_de_32_conexoes_fica_abaixo_do_teto() {
    let listener = Listener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let servidor = tokio::spawn(async move {
        let mut recebidas = 0;
        while recebidas < 32 {
            let Ok(mut conexao) = listener.accept().await else {
                break;
            };
            let mut buf = [0u8; 64];
            let _ = conexao.ler(&mut buf).await;
            recebidas += 1;
        }
    });

    let mut clientes = Vec::new();
    for _ in 0..32 {
        clientes.push(tokio::spawn(async move {
            let inicio = Instant::now();
            let stream = TcpStream::connect(endereco).await.expect("conecta");
            let mut conexao = Conexao::nova(stream).expect("envolve socket");
            let prazo = Duration::from_millis(PerfilDeRede::medido().timeout_ocioso_ms);
            conexao.escrever(b"ping", prazo).await.expect("escreve");
            u64::try_from(inicio.elapsed().as_millis()).unwrap_or(u64::MAX)
        }));
    }
    let mut latencias = Vec::new();
    for cliente in clientes {
        latencias.push(cliente.await.unwrap());
    }
    latencias.sort_unstable();
    let p95 = latencias[(latencias.len() * 95).div_ceil(100) - 1];
    assert_eq!(latencias.len(), 32);
    assert!(p95 < 2_000, "p95={p95}ms");
    servidor.await.unwrap();
}
