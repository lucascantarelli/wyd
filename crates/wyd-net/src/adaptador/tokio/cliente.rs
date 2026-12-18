//! Cliente TCP sobre Tokio (`N4`): conecta bytes crus sem interpretar protocolo.

use std::time::Duration;

use tokio::net::TcpStream;

use crate::adaptador::tokio::servidor::ConexaoTokio;
use crate::error::Erro;

/// Conecta a um endereço e devolve uma conexão do adaptador.
pub async fn conectar(endereco: impl tokio::net::ToSocketAddrs) -> Result<ConexaoTokio, Erro> {
    let stream = TcpStream::connect(endereco).await?;
    ConexaoTokio::nova(stream)
}

/// Conecta com prazo explícito; estouro vira [`Erro::Timeout`].
pub async fn conectar_com_prazo(
    endereco: impl tokio::net::ToSocketAddrs,
    prazo: Duration,
) -> Result<ConexaoTokio, Erro> {
    match tokio::time::timeout(prazo, TcpStream::connect(endereco)).await {
        Ok(Ok(stream)) => ConexaoTokio::nova(stream),
        Ok(Err(erro)) => Err(Erro::Io(erro)),
        Err(_) => Err(Erro::Timeout {
            operacao: "conexao",
        }),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::adaptador::tokio::servidor::ListenerTokio;
    use crate::porta::transporte::Transporte;

    #[tokio::test]
    async fn cliente_conecta_e_envia_bytes_ao_listener() {
        let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let cliente = tokio::spawn(async move {
            let mut conexao = conectar(endereco).await.unwrap();
            let prazo = Duration::from_millis(
                crate::modelo::perfil::PerfilDeRede::medido().timeout_ocioso_ms,
            );
            Transporte::escrever_com_timeout(&mut conexao, b"oi", prazo)
                .await
                .unwrap();
        });
        let mut servidor = listener.accept().await.unwrap();
        let mut buf = [0u8; 4];
        let n = Transporte::ler(&mut servidor, &mut buf).await.unwrap();
        assert_eq!(&buf[..n], b"oi");
        cliente.await.unwrap();
    }
}
