use super::super::{
    aceitar_conexoes, escrever_resposta, Resposta, MAX_CABECALHO, MAX_CONEXOES_SIMULTANEAS,
    MAX_CORPO, PRAZO_REQUISICAO,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, Semaphore};
use tokio::time::timeout;

#[test]
fn prazos_e_limites_documentados_batem_com_o_codigo() {
    use crate::adaptadores::saida::wyd_server::configuracao::PRAZO_CONTROLE;
    use crate::bootstrap::banco::{
        MAX_CONEXOES, OCIOSIDADE_MAX, PRAZO_AQUISICAO, PRAZO_CONTROLE_TOTAL, PRAZO_TRANSACAO,
        VIDA_MAX,
    };

    assert_eq!(MAX_CABECALHO, 16 * 1024);
    assert_eq!(MAX_CORPO, 2 * 1024 * 1024);
    assert_eq!(PRAZO_REQUISICAO, Duration::from_secs(5));
    assert_eq!(MAX_CONEXOES_SIMULTANEAS, 32);
    assert_eq!(PRAZO_TRANSACAO, Duration::from_secs(2));
    assert_eq!(PRAZO_CONTROLE, Duration::from_millis(1500));
    assert_eq!(PRAZO_CONTROLE_TOTAL, Duration::from_millis(3500));
    assert_eq!(PRAZO_CONTROLE_TOTAL, PRAZO_TRANSACAO + PRAZO_CONTROLE);
    assert_eq!(PRAZO_AQUISICAO, Duration::from_secs(30));
    assert_eq!(MAX_CONEXOES, 10);
    assert_eq!(OCIOSIDADE_MAX, Duration::from_secs(600));
    assert_eq!(VIDA_MAX, Duration::from_secs(1800));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn respeita_teto_de_conexoes_e_atende_excedente_quando_uma_vaga_livra() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let (ocupou_tx, mut ocupou_rx) = mpsc::unbounded_channel();
    let liberar = Arc::new(Semaphore::new(0));
    let atendidas = Arc::new(AtomicUsize::new(0));
    let servidor = {
        let atendidas = Arc::clone(&atendidas);
        let liberar = Arc::clone(&liberar);
        tokio::spawn(async move {
            aceitar_conexoes(listener, MAX_CONEXOES_SIMULTANEAS, move |mut conexao| {
                let ocupou_tx = ocupou_tx.clone();
                let liberar = Arc::clone(&liberar);
                let atendidas = Arc::clone(&atendidas);
                async move {
                    let mut buffer = [0u8; 512];
                    let _ = conexao.read(&mut buffer).await?;
                    atendidas.fetch_add(1, Ordering::SeqCst);
                    let _ = ocupou_tx.send(());
                    let _ = liberar.acquire().await;
                    escrever_resposta(
                        &mut conexao,
                        &Resposta::nova(200, "{\"status\":\"ok\"}"),
                        Duration::from_secs(1),
                    )
                    .await
                }
            })
            .await
        })
    };

    let requisicao = b"GET /health HTTP/1.1\r\nHost: local\r\n\r\n";
    let mut clientes = Vec::with_capacity(MAX_CONEXOES_SIMULTANEAS);
    for _ in 0..MAX_CONEXOES_SIMULTANEAS {
        let mut cliente = TcpStream::connect(endereco).await.unwrap();
        cliente.write_all(requisicao).await.unwrap();
        timeout(Duration::from_secs(1), ocupou_rx.recv())
            .await
            .unwrap()
            .unwrap();
        clientes.push(cliente);
    }
    assert_eq!(atendidas.load(Ordering::SeqCst), MAX_CONEXOES_SIMULTANEAS);

    let mut excedente = TcpStream::connect(endereco).await.unwrap();
    excedente.write_all(requisicao).await.unwrap();
    let mut primeiro_byte = [0u8; 1];
    assert!(timeout(
        Duration::from_millis(100),
        excedente.read(&mut primeiro_byte)
    )
    .await
    .is_err());
    assert_eq!(atendidas.load(Ordering::SeqCst), MAX_CONEXOES_SIMULTANEAS);

    liberar.add_permits(1);
    timeout(Duration::from_secs(1), ocupou_rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        atendidas.load(Ordering::SeqCst),
        MAX_CONEXOES_SIMULTANEAS + 1
    );
    liberar.add_permits(MAX_CONEXOES_SIMULTANEAS);
    let mut saida = Vec::new();
    timeout(Duration::from_secs(1), excedente.read_to_end(&mut saida))
        .await
        .unwrap()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&saida).starts_with("HTTP/1.1 200 OK\r\n"),
        "{saida:?}"
    );

    for mut cliente in clientes {
        let mut saida = Vec::new();
        timeout(Duration::from_secs(1), cliente.read_to_end(&mut saida))
            .await
            .unwrap()
            .unwrap();
        assert!(
            String::from_utf8_lossy(&saida).starts_with("HTTP/1.1 200 OK\r\n"),
            "{saida:?}"
        );
    }

    servidor.abort();
    let _ = servidor.await;
}
