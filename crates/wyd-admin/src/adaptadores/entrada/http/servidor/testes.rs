use super::*;
use tokio::io::{duplex, AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

mod conexoes;

fn requisicao_com_corpo(tamanho: usize) -> String {
    format!("POST /x HTTP/1.1\r\nHost: local\r\nContent-Length: {tamanho}\r\n\r\n")
}

async fn resposta_de(requisicao: &str) -> String {
    let (mut cliente, servidor) = duplex(2048);
    cliente.write_all(requisicao.as_bytes()).await.unwrap();
    cliente.shutdown().await.unwrap();
    atender_conexao(servidor, Duration::from_secs(1), |_| async {
        Resposta::nova(200, "{}")
    })
    .await
    .unwrap();
    let mut saida = String::new();
    timeout(Duration::from_secs(1), cliente.read_to_string(&mut saida))
        .await
        .unwrap()
        .unwrap();
    saida
}

fn requisicao_de_cabecalho(total: usize) -> String {
    let inicio = "GET /health HTTP/1.1\r\nX: ";
    let fim = "\r\n\r\n";
    assert!(total >= inicio.len() + fim.len());
    format!(
        "{inicio}{}{fim}",
        "a".repeat(total - inicio.len() - fim.len())
    )
}

#[tokio::test]
async fn aceita_cabecalho_no_limite_e_corpo_pequeno() {
    let (mut cliente, mut servidor) = duplex(MAX_CABECALHO + 32);
    let cabecalho = requisicao_de_cabecalho(MAX_CABECALHO);
    cliente.write_all(cabecalho.as_bytes()).await.unwrap();
    drop(cliente);
    let lida = timeout(Duration::from_secs(1), ler_requisicao(&mut servidor))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(lida.len(), MAX_CABECALHO);

    let (mut cliente, mut servidor) = duplex(1024);
    cliente
        .write_all(b"POST /x HTTP/1.1\r\nHost: local\r\nContent-Length: 4\r\n\r\nabcd")
        .await
        .unwrap();
    drop(cliente);
    let lida = timeout(Duration::from_secs(1), ler_requisicao(&mut servidor))
        .await
        .unwrap()
        .unwrap();
    assert!(lida.ends_with("\r\n\r\nabcd"));
}

#[tokio::test]
async fn recusa_cabecalho_acima_do_limite_sem_esperar_o_fim() {
    let (mut cliente, mut servidor) = duplex(MAX_CABECALHO + 4096);
    let dados = vec![b'a'; MAX_CABECALHO + 1];
    cliente.write_all(&dados).await.unwrap();
    let resultado = timeout(Duration::from_secs(1), ler_requisicao(&mut servidor))
        .await
        .unwrap();
    assert!(matches!(resultado, Err(FalhaLeitura::CabecalhoGrande)));

    let (mut cliente, mut servidor) = duplex(MAX_CABECALHO + 64);
    let dados = requisicao_de_cabecalho(MAX_CABECALHO + 1);
    cliente.write_all(dados.as_bytes()).await.unwrap();
    let resultado = timeout(Duration::from_secs(1), ler_requisicao(&mut servidor))
        .await
        .unwrap();
    assert!(matches!(resultado, Err(FalhaLeitura::CabecalhoGrande)));
    drop(cliente);
}

#[tokio::test]
async fn recusa_corpo_declarado_acima_do_limite_antes_de_ler_o_corpo() {
    let (mut cliente, mut servidor) = duplex(1024);
    let dados = requisicao_com_corpo(MAX_CORPO + 1);
    cliente.write_all(dados.as_bytes()).await.unwrap();
    let resultado = timeout(Duration::from_secs(1), ler_requisicao(&mut servidor))
        .await
        .unwrap();
    assert!(matches!(resultado, Err(FalhaLeitura::CorpoGrande)));
    drop(cliente);
}

#[tokio::test]
async fn recusa_cabecalho_incompleto_quando_o_cliente_fecha() {
    let saida = resposta_de("GET /health HTTP/1.1\r\nHost: local").await;
    assert!(saida.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{saida}");
    assert!(saida.contains("ADM_INVALID_HEADER"), "{saida}");
}

#[tokio::test]
async fn recusa_corpo_menor_que_o_content_length_declarado() {
    let saida = resposta_de("POST /x HTTP/1.1\r\nHost: local\r\nContent-Length: 4\r\n\r\nab").await;
    assert!(saida.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{saida}");
    assert!(saida.contains("ADM_INVALID_BODY"), "{saida}");
}

#[tokio::test]
async fn recusa_content_length_nao_numerico() {
    let saida = resposta_de("POST /x HTTP/1.1\r\nHost: local\r\nContent-Length: abc\r\n\r\n").await;
    assert!(saida.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{saida}");
    assert!(saida.contains("ADM_INVALID_HEADER"), "{saida}");
}

#[tokio::test]
async fn recusa_content_length_numerico_acima_do_limite_com_overflow() {
    let saida = resposta_de(
        "POST /x HTTP/1.1\r\nHost: local\r\nContent-Length: 999999999999999999999999999999999999\r\n\r\n",
    )
    .await;
    assert!(
        saida.starts_with("HTTP/1.1 413 Payload Too Large\r\n"),
        "{saida}"
    );
    assert!(saida.contains("ADM_PAYLOAD_TOO_LARGE"), "{saida}");
}

#[tokio::test]
async fn recusa_content_length_conflitante() {
    let saida = resposta_de(
        "POST /x HTTP/1.1\r\nHost: local\r\nContent-Length: 4\r\nContent-Length: 5\r\n\r\n",
    )
    .await;
    assert!(saida.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{saida}");
    assert!(saida.contains("ADM_INVALID_HEADER"), "{saida}");
}

#[tokio::test]
async fn atender_responde_408_quando_o_corpo_nao_chega_no_prazo() {
    let (mut cliente, servidor) = duplex(2048);
    cliente
        .write_all(b"POST /x HTTP/1.1\r\nHost: local\r\nContent-Length: 4\r\n\r\nab")
        .await
        .unwrap();
    let atendimento = tokio::spawn(atender_conexao(
        servidor,
        Duration::from_millis(50),
        |_| async { Resposta::nova(200, "{}") },
    ));
    let mut saida = String::new();
    timeout(Duration::from_secs(1), cliente.read_to_string(&mut saida))
        .await
        .unwrap()
        .unwrap();
    atendimento.await.unwrap().unwrap();
    assert!(saida.starts_with("HTTP/1.1 408 Request Timeout\r\n"));
    assert!(saida.contains("ADM_REQUEST_TIMEOUT"));
}

#[tokio::test]
async fn atender_responde_413_para_corpo_grande() {
    let (mut cliente, servidor) = duplex(2048);
    cliente
        .write_all(requisicao_com_corpo(MAX_CORPO + 1).as_bytes())
        .await
        .unwrap();
    let atendimento = tokio::spawn(atender_conexao(
        servidor,
        Duration::from_secs(1),
        |_| async { Resposta::nova(200, "{}") },
    ));
    let mut saida = String::new();
    timeout(Duration::from_secs(1), cliente.read_to_string(&mut saida))
        .await
        .unwrap()
        .unwrap();
    atendimento.await.unwrap().unwrap();
    assert!(saida.starts_with("HTTP/1.1 413 Payload Too Large\r\n"));
    assert!(saida.contains("ADM_PAYLOAD_TOO_LARGE"));
}

#[tokio::test]
async fn atender_responde_408_quando_a_leitura_estoura_o_prazo() {
    let (mut cliente, servidor) = duplex(2048);
    cliente
        .write_all(b"POST /x HTTP/1.1\r\nHost: local\r\n")
        .await
        .unwrap();
    let atendimento = tokio::spawn(atender_conexao(
        servidor,
        Duration::from_millis(50),
        |_| async { Resposta::nova(200, "{}") },
    ));
    let mut saida = String::new();
    timeout(Duration::from_secs(1), cliente.read_to_string(&mut saida))
        .await
        .unwrap()
        .unwrap();
    atendimento.await.unwrap().unwrap();
    assert!(saida.starts_with("HTTP/1.1 408 Request Timeout\r\n"));
    assert!(saida.contains("ADM_REQUEST_TIMEOUT"));
}

#[tokio::test]
async fn atender_responde_504_quando_a_acao_estoura_o_prazo() {
    let (mut cliente, servidor) = duplex(2048);
    cliente
        .write_all(b"GET /ready HTTP/1.1\r\nX-Trace-Id: trace-teste\r\n\r\n")
        .await
        .unwrap();
    let atendimento = tokio::spawn(atender_conexao(
        servidor,
        Duration::from_millis(50),
        |_| async { std::future::pending::<Resposta>().await },
    ));
    let mut saida = String::new();
    timeout(Duration::from_secs(1), cliente.read_to_string(&mut saida))
        .await
        .unwrap()
        .unwrap();
    atendimento.await.unwrap().unwrap();
    assert!(saida.starts_with("HTTP/1.1 504 Gateway Timeout\r\n"));
    assert!(saida.contains("ADM_UPSTREAM_TIMEOUT"));
    assert!(saida.contains("trace-teste"));
}

#[tokio::test]
async fn prazo_total_inclui_a_escrita_da_resposta() {
    let (mut cliente, servidor) = duplex(2048);
    cliente
        .write_all(b"GET /health HTTP/1.1\r\nHost: local\r\n\r\n")
        .await
        .unwrap();
    let prazo = Duration::from_millis(1000);
    let inicio = Instant::now();
    let resultado = atender_conexao(servidor, prazo, |_| async {
        tokio::time::sleep(Duration::from_millis(600)).await;
        Resposta::nova(200, "x".repeat(4096))
    })
    .await;
    assert_eq!(resultado.unwrap_err().kind(), io::ErrorKind::TimedOut);
    let decorrido = inicio.elapsed();
    assert!(
        decorrido < prazo + Duration::from_millis(250),
        "a escrita da resposta passou do prazo total: {decorrido:?}"
    );
}

#[tokio::test]
async fn atender_entrega_a_requisicao_ao_despacho() {
    let (mut cliente, servidor) = duplex(2048);
    cliente
        .write_all(b"GET /health HTTP/1.1\r\nHost: local\r\n\r\n")
        .await
        .unwrap();
    cliente.shutdown().await.unwrap();
    let atendimento = tokio::spawn(atender_conexao(
        servidor,
        Duration::from_secs(1),
        |requisicao| async move {
            Resposta::nova(
                200,
                if requisicao.starts_with("GET /health") {
                    "ok"
                } else {
                    "nao"
                },
            )
        },
    ));
    let mut saida = String::new();
    timeout(Duration::from_secs(1), cliente.read_to_string(&mut saida))
        .await
        .unwrap()
        .unwrap();
    atendimento.await.unwrap().unwrap();
    assert!(saida.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(saida.ends_with("ok"));
}
