//! Processo de canal: sobe, aceita, para drenando e reinicia sem vazar.

use std::sync::Arc;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use wyd_server::composition::{executar_em, FilaEntrega};

async fn ciclo(fila: Arc<FilaEntrega>, conexoes: usize) -> usize {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let endereco = listener.local_addr().expect("addr");
    let (parar, receptor) = watch::channel(false);
    let servidor = tokio::spawn(async move { executar_em(listener, fila, receptor).await });
    for _ in 0..conexoes {
        let mut stream = TcpStream::connect(endereco).await.expect("conecta");
        stream.write_all(b"canal").await.expect("escreve");
    }
    tokio::time::sleep(Duration::from_millis(80)).await;
    parar.send(true).expect("para");
    let resumo = servidor.await.expect("join").expect("executa");
    assert_eq!(resumo.conexoes as usize, conexoes);
    resumo.drenados
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restart_limpa_fila_e_sobe_de_novo() {
    let fila = Arc::new(FilaEntrega::nova(32).expect("fila"));
    assert_eq!(ciclo(Arc::clone(&fila), 2).await, 2);
    assert_eq!(fila.pendentes(), 0);
    assert_eq!(ciclo(Arc::clone(&fila), 1).await, 1);
    assert_eq!(fila.pendentes(), 0);
}
