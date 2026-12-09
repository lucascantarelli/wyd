//! Sonda TCP de saúde — o `GET /health` que o `HEALTHCHECK` do container faz.
//!
//! O `wyd-admin` e o `wyd-server` falam com o próprio processo por TCP depois do boot:
//! sem o cliente HTTP na imagem, a sonda é uma conexão mais uma linha de status. A
//! implementação mora aqui, uma vez só, porque os dois serviços usam o mesmo contrato
//! (`ORG-03` da pauta do `wyd-ops`) e uma correção em uma cópia não chegava na outra.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

/// Verdadeiro quando a linha de status HTTP é 200.
#[must_use]
pub fn status_ok(linha: &str) -> bool {
    linha.starts_with("HTTP/1.1 200") || linha.starts_with("HTTP/1.0 200")
}

/// Sonda o próprio processo por TCP em `endereco` — usada pelo `HEALTHCHECK` do container.
///
/// Envia `GET /health` e devolve `Ok(true)` quando a linha de status é 200. Erro de
/// conexão, de escrita ou de leitura volta no [`std::io::Result`]: o chamador decide se
/// aquilo reprova o processo.
pub fn sondar(endereco: &str) -> std::io::Result<bool> {
    let mut conexao = TcpStream::connect(endereco)?;
    conexao.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut leitor = BufReader::new(conexao);
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
    Ok(status_ok(&linha))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn status_ok_reconhece_apenas_200() {
        assert!(status_ok("HTTP/1.1 200 OK\r\n"));
        assert!(status_ok("HTTP/1.0 200 OK\r\n"));
        assert!(!status_ok("HTTP/1.1 503 Service Unavailable\r\n"));
        assert!(!status_ok(""));
    }

    #[test]
    fn sondar_le_a_linha_de_status_do_proprio_processo() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
        let endereco = listener.local_addr().expect("endereço").to_string();
        let servidor = std::thread::spawn(move || {
            let (mut conexao, _) = listener.accept().expect("conexão");
            let mut pedido = String::new();
            {
                let mut leitor = BufReader::new(&conexao);
                leitor.read_line(&mut pedido).expect("pedido");
            }
            assert!(pedido.starts_with("GET /health"), "pedido: {pedido}");
            conexao
                .write_all(b"HTTP/1.1 200 OK\r\n\r\n")
                .expect("resposta");
        });
        assert!(sondar(&endereco).expect("conexão aceita"));
        servidor.join().expect("thread da sonda");
    }
}
