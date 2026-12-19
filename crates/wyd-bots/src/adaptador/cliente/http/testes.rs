use super::*;
use std::net::TcpListener;
use std::sync::mpsc;

#[test]
fn requisitar_envia_rota_e_devolve_status() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = listener.local_addr().unwrap();
    let (tx, rx) = mpsc::channel();
    let servidor = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 1024];
        let lidos = stream.read(&mut buf).unwrap();
        tx.send(String::from_utf8_lossy(&buf[..lidos]).into_owned())
            .unwrap();
        stream
            .write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}",
            )
            .unwrap();
    });
    let cliente = ClienteHttp::novo(Alvo { endereco });
    let obtido = cliente
        .status("/ready", Duration::from_millis(500))
        .expect("resposta válida");
    assert_eq!(obtido, 200);
    let requisicao = rx.recv().unwrap();
    assert!(requisicao.starts_with(&format!("GET /ready HTTP/1.1\r\nHost: {endereco}\r\n")));
    servidor.join().unwrap();
}

#[test]
fn status_recusa_resposta_vazia_sem_status_e_invalida() {
    assert_eq!(status(""), Err(ErroHttp::RespostaVazia));
    assert_eq!(status("HTTP/1.1\r\n"), Err(ErroHttp::StatusAusente));
    assert_eq!(
        status("HTTP/1.1 abc OK\r\n"),
        Err(ErroHttp::StatusInvalido("HTTP/1.1 abc OK".to_string()))
    );
    assert_eq!(status("HTTP/1.1 503 Service Unavailable\r\n"), Ok(503));
}

#[test]
fn consumir_corpo_aceita_no_limite_e_recusa_acima_sem_acumular() {
    fn consumir(dados: &[u8], limite: usize) -> Result<usize, ErroHttp> {
        let mut cursor = std::io::Cursor::new(dados);
        consumir_corpo(limite, 0, |buffer| {
            cursor
                .read(buffer)
                .map_err(|erro| ErroHttp::Leitura(erro.to_string()))
        })
    }
    assert_eq!(consumir(&[b'a'; 16], 16), Ok(16));
    assert_eq!(
        consumir(&[b'a'; 17], 16),
        Err(ErroHttp::RespostaGrande { limite: 16 })
    );
}

#[test]
fn erro_de_prazo_tem_mensagem_estavel_para_o_relatorio() {
    assert_eq!(
        ErroHttp::PrazoRecebimento.to_string(),
        "prazo de recebimento esgotado"
    );
    assert_eq!(ErroHttp::PrazoTotal.to_string(), "prazo total esgotado");
    assert_eq!(
        ErroHttp::RespostaGrande { limite: 16 }.to_string(),
        "resposta excede o limite de 16 bytes"
    );
}
