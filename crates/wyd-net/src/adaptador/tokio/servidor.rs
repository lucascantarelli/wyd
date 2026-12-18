//! Listener e conexão TCP sobre Tokio (`RF-NET-001`, `RF-NET-004`, `RNF-NET-004`, `N4`).
//!
//! O transporte move bytes e não interpreta opcode, `KeyWord` ou payload: enquadramento e
//! semântica são do `wyd-protocol`/`wyd-core`. O limite de leitura é explícito para que um
//! cabeçalho malicioso não faça o processo alocar o tamanho anunciado.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;

use crate::adaptador::tokio::conexao::{EscritorTokio, RuntimeTokio};
use crate::error::Erro;
use crate::modelo::limite::MAX_BLOCO;
use crate::porta::metricas::Metricas;
use crate::porta::transporte::Transporte;

/// Listener TCP preso a um endereço local.
#[derive(Debug)]
pub struct ListenerTokio {
    inner: TcpListener,
}

impl ListenerTokio {
    /// Abre o listener; em desenvolvimento o chamador passa `127.0.0.1:0`.
    pub async fn bind(endereco: impl tokio::net::ToSocketAddrs) -> Result<Self, Erro> {
        Ok(Self {
            inner: TcpListener::bind(endereco).await?,
        })
    }

    /// Envolve um listener padrão já aberto; exige contexto de runtime Tokio.
    pub fn de_std(listener: std::net::TcpListener) -> Result<Self, Erro> {
        listener.set_nonblocking(true)?;
        Ok(Self {
            inner: TcpListener::from_std(listener)?,
        })
    }

    /// Endereço efetivo, útil quando a porta pedida é `0`.
    pub fn local_addr(&self) -> Result<SocketAddr, Erro> {
        Ok(self.inner.local_addr()?)
    }

    /// Aceita a próxima conexão e devolve o socket e o endereço do par.
    pub async fn aceitar(&self) -> Result<(ConexaoTokio, SocketAddr), Erro> {
        let (stream, endereco) = self.inner.accept().await?;
        Ok((ConexaoTokio::nova(stream)?, endereco))
    }

    /// Aceita a próxima conexão e devolve só o socket envolto.
    pub async fn accept(&self) -> Result<ConexaoTokio, Erro> {
        Ok(self.aceitar().await?.0)
    }
}

/// Uma conexão TCP; a posse é exclusiva de uma sessão, com escrita clonável e serializada.
#[derive(Debug)]
pub struct ConexaoTokio {
    leitura: OwnedReadHalf,
    escrita: Arc<Mutex<OwnedWriteHalf>>,
    socket: Arc<std::net::TcpStream>,
}

impl ConexaoTokio {
    /// Envolve um socket Tokio já aceito ou conectado; exige contexto de runtime.
    pub fn nova(stream: TcpStream) -> Result<Self, Erro> {
        let std_stream = stream.into_std()?;
        Self::de_std(std_stream)
    }

    /// Envolve um socket padrão, mantendo um clone para desligamento externo; exige
    /// contexto de runtime Tokio.
    pub fn de_std(stream: std::net::TcpStream) -> Result<Self, Erro> {
        stream.set_nonblocking(true)?;
        let socket = Arc::new(stream.try_clone()?);
        let tokio_stream = TcpStream::from_std(stream)?;
        let (leitura, escrita) = tokio_stream.into_split();
        Ok(Self {
            leitura,
            escrita: Arc::new(Mutex::new(escrita)),
            socket,
        })
    }

    /// Lê até `MAX_BLOCO` bytes; `0` significa EOF.
    pub async fn ler(&mut self, destino: &mut [u8]) -> Result<usize, Erro> {
        if destino.len() > MAX_BLOCO {
            return Err(Erro::AcimaDoLimite {
                recebido: destino.len(),
                maximo: MAX_BLOCO,
            });
        }
        Ok(self.leitura.read(destino).await?)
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

    /// Escreve todos os bytes com prazo explícito, sem aceitar bloco acima do limite;
    /// estouro vira `Erro::Timeout { operacao: "escrita" }` e desliga o socket para não
    /// continuar depois de uma escrita parcial. A sessão deriva o prazo do perfil; este é
    /// o único primitivo de escrita no socket e o `EscritorTokio` reutiliza o mesmo
    /// caminho com o prazo ocioso do perfil, métricas e fechamento próprios.
    pub async fn escrever(&mut self, dados: &[u8], prazo: Duration) -> Result<(), Erro> {
        escrever_na_metade_com_prazo(&self.escrita, &self.socket, dados, prazo).await
    }

    /// Fecha o sentido de escrita depois de esvaziar o buffer do socket.
    pub async fn encerrar(&mut self) -> Result<(), Erro> {
        let mut escrita = self.escrita.lock().await;
        escrita.shutdown().await?;
        Ok(())
    }

    /// Endereço do par, quando o socket ainda está ligado.
    pub fn peer_addr(&self) -> Result<SocketAddr, Erro> {
        Ok(self.socket.peer_addr()?)
    }

    /// Escritor clonável que compartilha a metade de escrita desta conexão, conta os bytes
    /// enviados e aplica `prazo` a cada operação de escrita. Uso interno do adaptador:
    /// o caminho público cria o escritor em `ConexaoDeRede::nova` com o prazo derivado do
    /// perfil.
    pub(crate) fn escritor(
        &self,
        runtime: &RuntimeTokio,
        metricas: Arc<dyn Metricas>,
        prazo: Duration,
    ) -> EscritorTokio {
        EscritorTokio::de_partes(
            Arc::clone(&self.escrita),
            Arc::clone(&self.socket),
            runtime,
            metricas,
            prazo,
        )
    }
}

pub(crate) async fn escrever_na_metade(
    escrita: &Mutex<OwnedWriteHalf>,
    dados: &[u8],
) -> Result<(), Erro> {
    if dados.len() > MAX_BLOCO {
        return Err(Erro::AcimaDoLimite {
            recebido: dados.len(),
            maximo: MAX_BLOCO,
        });
    }
    let mut escrita = escrita.lock().await;
    escrita.write_all(dados).await?;
    escrita.flush().await?;
    Ok(())
}

pub(crate) async fn escrever_na_metade_com_prazo(
    escrita: &Mutex<OwnedWriteHalf>,
    socket: &std::net::TcpStream,
    dados: &[u8],
    prazo: Duration,
) -> Result<(), Erro> {
    match tokio::time::timeout(prazo, escrever_na_metade(escrita, dados)).await {
        Ok(resultado) => resultado,
        Err(_) => {
            let _ = socket.shutdown(std::net::Shutdown::Both);
            Err(Erro::Timeout {
                operacao: "escrita",
            })
        }
    }
}

impl Transporte for ConexaoTokio {
    async fn ler(&mut self, destino: &mut [u8]) -> Result<usize, Erro> {
        ConexaoTokio::ler(self, destino).await
    }

    async fn escrever_com_timeout(&mut self, dados: &[u8], prazo: Duration) -> Result<(), Erro> {
        ConexaoTokio::escrever(self, dados, prazo).await
    }

    async fn encerrar(&mut self) -> Result<(), Erro> {
        ConexaoTokio::encerrar(self).await
    }

    async fn ler_com_timeout(
        &mut self,
        destino: &mut [u8],
        prazo: Duration,
    ) -> Result<usize, Erro> {
        ConexaoTokio::ler_com_timeout(self, destino, prazo).await
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use tokio::net::TcpStream;

    #[tokio::test]
    async fn transporta_bytes_em_loopback() {
        let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let prazo =
            Duration::from_millis(crate::modelo::perfil::PerfilDeRede::medido().timeout_ocioso_ms);
        let cliente = tokio::spawn(async move {
            let mut c = ConexaoTokio::nova(TcpStream::connect(endereco).await.unwrap()).unwrap();
            c.escrever(b"handshake", prazo).await.unwrap();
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
        let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let payload = vec![0x5a; 32 * 1024];
        let esperado = payload.clone();
        let prazo =
            Duration::from_millis(crate::modelo::perfil::PerfilDeRede::medido().timeout_ocioso_ms);
        let cliente = tokio::spawn(async move {
            let mut c = ConexaoTokio::nova(TcpStream::connect(endereco).await.unwrap()).unwrap();
            c.escrever(&payload, prazo).await.unwrap();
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
        let listener = ListenerTokio::bind("127.0.0.1:0").await.unwrap();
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
