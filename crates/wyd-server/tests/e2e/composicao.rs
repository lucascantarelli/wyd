//! Processo de canal: sobe, aceita, para drenando e reinicia sem vazar.

use std::sync::Arc;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use wyd_server::bootstrap::composicao::{executar_em, FilaEntrega, MotorDoCanal};
use wyd_server::dominio::canal::Canal;

use super::login_comum::ARRANQUE;

fn motor() -> MotorDoCanal {
    MotorDoCanal::do_canal(&Canal::novo(1, 1).expect("canal"))
}

async fn ciclo(fila: Arc<FilaEntrega>, conexoes: usize) -> (usize, u64) {
    let listener = {
        let _guard = ARRANQUE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        TcpListener::from_std(listener).expect("tokio listener")
    };
    let endereco = listener.local_addr().expect("addr");
    let (parar, receptor) = watch::channel(false);
    let observada = Arc::clone(&fila);
    let servidor =
        tokio::spawn(async move { executar_em(listener, fila, motor(), receptor).await });
    for _ in 0..conexoes {
        let mut stream = TcpStream::connect(endereco).await.expect("conecta");
        stream.write_all(b"canal").await.expect("escreve");
    }
    tokio::time::timeout(Duration::from_secs(5), async {
        while observada.pendentes() < conexoes {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("eventos enfileirados");
    parar.send(true).expect("para");
    let resumo = servidor.await.expect("join").expect("executa");
    assert_eq!(resumo.conexoes as usize, conexoes);
    (resumo.drenados, resumo.ticks)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restart_limpa_fila_e_sobe_de_novo() {
    let fila = Arc::new(FilaEntrega::nova(32).expect("fila"));
    assert_eq!(ciclo(Arc::clone(&fila), 2).await, (2, 3));
    assert_eq!(fila.pendentes(), 0);
    assert_eq!(ciclo(Arc::clone(&fila), 1).await, (1, 2));
    assert_eq!(fila.pendentes(), 0);
}
