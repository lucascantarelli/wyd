//! Transporte TCP assíncrono (`RF-NET-001`, `RF-NET-004`, `RNF-NET-004`).
//!
//! O transporte move bytes e não interpreta opcode, `KeyWord` ou payload: enquadramento e
//! semântica são do `wyd-protocol`/`wyd-core`. O limite de leitura é explícito para que um
//! cabeçalho malicioso não faça o processo alocar o tamanho anunciado.

use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::error::Erro;

/// Maior bloco aceito em uma leitura; acima disso a conexão falha sem alocar o restante.
pub const MAX_BLOCO: usize = 64 * 1024;

/// Listener TCP preso a um endereço local.
#[derive(Debug)]
pub struct Listener {
    inner: TcpListener,
}

impl Listener {
    /// Abre o listener; em desenvolvimento o chamador passa `127.0.0.1:0`.
    pub async fn bind(endereco: impl tokio::net::ToSocketAddrs) -> Result<Self, Erro> {
        Ok(Self {
            inner: TcpListener::bind(endereco).await?,
        })
    }

    /// Endereço efetivo, útil quando a porta pedida é `0`.
    pub fn local_addr(&self) -> Result<SocketAddr, Erro> {
        Ok(self.inner.local_addr()?)
    }

    /// Aceita a próxima conexão e devolve o socket envolvido.
    pub async fn accept(&self) -> Result<Conexao, Erro> {
        let (stream, _) = self.inner.accept().await?;
        Ok(Conexao::nova(stream))
    }
}

/// Uma conexão TCP; a posse é exclusiva de uma sessão.
#[derive(Debug)]
pub struct Conexao {
    stream: TcpStream,
}

impl Conexao {
    /// Envolve um socket já aceito ou conectado.
    pub fn nova(stream: TcpStream) -> Self {
        Self { stream }
    }

    /// Lê até `MAX_BLOCO` bytes; `0` significa EOF.
    pub async fn ler(&mut self, destino: &mut [u8]) -> Result<usize, Erro> {
        if destino.len() > MAX_BLOCO {
            return Err(Erro::AcimaDoLimite {
                recebido: destino.len(),
                maximo: MAX_BLOCO,
            });
        }
        Ok(self.stream.read(destino).await?)
    }

    /// Lê com prazo explícito; estouro vira `Erro::Timeout`, nunca laço infinito.
    pub async fn ler_com_timeout(
        &mut self,
        destino: &mut [u8],
        prazo: Duration,
    ) -> Result<usize, Erro> {
        tokio::time::timeout(prazo, self.ler(destino))
            .await
            .map_err(|_| Erro::Timeout {
                operacao: "leitura",
            })?
    }

    /// Escreve todos os bytes, sem aceitar bloco acima do limite.
    pub async fn escrever(&mut self, dados: &[u8]) -> Result<(), Erro> {
        if dados.len() > MAX_BLOCO {
            return Err(Erro::AcimaDoLimite {
                recebido: dados.len(),
                maximo: MAX_BLOCO,
            });
        }
        self.stream.write_all(dados).await?;
        self.stream.flush().await?;
        Ok(())
    }

    /// Fecha o sentido de escrita depois de esvaziar o buffer do socket.
    pub async fn encerrar(&mut self) -> Result<(), Erro> {
        self.stream.shutdown().await?;
        Ok(())
    }

    /// Endereço do par, quando o socket ainda está ligado.
    pub fn peer_addr(&self) -> Result<SocketAddr, Erro> {
        Ok(self.stream.peer_addr()?)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use tokio::net::TcpStream;

    #[tokio::test]
    async fn transporta_bytes_em_loopback() {
        let listener = Listener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let cliente = tokio::spawn(async move {
            let mut c = Conexao::nova(TcpStream::connect(endereco).await.unwrap());
            c.escrever(b"handshake").await.unwrap();
            c.encerrar().await.unwrap();
        });
        let mut servidor = listener.accept().await.unwrap();
        let mut buf = [0u8; 16];
        let n = servidor.ler(&mut buf).await.unwrap();
        assert_eq!(&buf[..n], b"handshake");
        cliente.await.unwrap();
    }

    #[tokio::test]
    async fn desconexao_em_voo_preserva_o_pacote_pendente() {
        let listener = Listener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let payload = vec![0x5a; 32 * 1024];
        let esperado = payload.clone();
        let cliente = tokio::spawn(async move {
            let mut c = Conexao::nova(TcpStream::connect(endereco).await.unwrap());
            c.escrever(&payload).await.unwrap();
            c.encerrar().await.unwrap();
        });
        let mut servidor = listener.accept().await.unwrap();
        let mut recebido = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let n = servidor.ler(&mut buf).await.unwrap();
            if n == 0 {
                break;
            }
            recebido.extend_from_slice(&buf[..n]);
        }
        assert_eq!(recebido, esperado);
        cliente.await.unwrap();
    }

    #[tokio::test]
    async fn bloco_acima_do_limite_falha_sem_ler() {
        let listener = Listener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let cliente = tokio::spawn(async move {
            let _ = TcpStream::connect(endereco).await;
        });
        let mut servidor = listener.accept().await.unwrap();
        let mut grande = vec![0u8; MAX_BLOCO + 1];
        let erro = servidor.ler(&mut grande).await.unwrap_err();
        assert!(matches!(erro, Erro::AcimaDoLimite { .. }));
        cliente.await.unwrap();
    }
}
