//! Servidor TCP: aceita conexão e serve HTTP/1.1.

use super::autenticacao::ConfigAuth;
use super::despacho::avaliar_com_banco_e_controle;
use super::requisicao::{content_length, encontrar, obter_header};
use super::resposta::{erro_json, Resposta};
use crate::adaptadores::saida::wyd_server::cliente_controle::ClienteControle;
use crate::bootstrap::banco::Banco;
use std::future::Future;
use std::io;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener as TokioTcpListener, TcpStream as TokioTcpStream};
use tokio::sync::Semaphore;
use tokio::time::{timeout, Instant};

/// Teto do cabeçalho HTTP (linha de pedido, cabeçalhos e terminador).
pub(super) const MAX_CABECALHO: usize = 16 * 1024;
/// Teto do corpo HTTP.
pub(super) const MAX_CORPO: usize = 2 * 1024 * 1024;
/// Prazo total do atendimento HTTP, alinhado ao `RNF-ADM-001`.
const PRAZO_REQUISICAO: Duration = Duration::from_secs(5);
/// Teto de conexões HTTP atendidas ao mesmo tempo.
pub(super) const MAX_CONEXOES_SIMULTANEAS: usize = 32;

/// Falha ao ler a requisição antes de chegar ao despacho.
#[derive(Debug)]
enum FalhaLeitura {
    /// Erro de transporte.
    Io(io::Error),
    /// Cabeçalho acima de [`MAX_CABECALHO`].
    CabecalhoGrande,
    /// Corpo declarado acima de [`MAX_CORPO`].
    CorpoGrande,
    /// Cliente fechou a conexão antes do terminador do cabeçalho.
    CabecalhoIncompleto,
    /// `Content-Length` não numérico ou repetido com valores diferentes.
    CabecalhoInvalido,
    /// Cliente fechou a conexão antes de enviar o corpo declarado.
    CorpoIncompleto,
}

impl From<io::Error> for FalhaLeitura {
    fn from(erro: io::Error) -> Self {
        Self::Io(erro)
    }
}

async fn atender_com_banco(
    conexao: TokioTcpStream,
    banco: Banco,
    config: ConfigAuth,
    controle: ClienteControle,
) -> std::io::Result<()> {
    atender_conexao(conexao, PRAZO_REQUISICAO, move |requisicao| async move {
        avaliar_com_banco_e_controle(&requisicao, &banco, &config, &controle).await
    })
    .await
}

async fn atender_conexao<S, F, Fut>(mut conexao: S, prazo: Duration, responder: F) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = Resposta>,
{
    let inicio = Instant::now();
    let resposta = match timeout(prazo, ler_requisicao(&mut conexao)).await {
        Ok(Ok(requisicao)) => {
            let trace = obter_header(&requisicao, "x-trace-id")
                .map(|valor| valor.trim().to_string())
                .unwrap_or_default();
            let restante = prazo.saturating_sub(inicio.elapsed());
            if restante.is_zero() {
                erro_json(504, "ADM_UPSTREAM_TIMEOUT", &trace)
            } else {
                match timeout(restante, responder(requisicao)).await {
                    Ok(resposta) => resposta,
                    Err(_) => erro_json(504, "ADM_UPSTREAM_TIMEOUT", &trace),
                }
            }
        }
        Ok(Err(FalhaLeitura::Io(erro))) => return Err(erro),
        Ok(Err(FalhaLeitura::CabecalhoGrande)) | Ok(Err(FalhaLeitura::CorpoGrande)) => {
            erro_json(413, "ADM_PAYLOAD_TOO_LARGE", "")
        }
        Ok(Err(FalhaLeitura::CabecalhoIncompleto)) | Ok(Err(FalhaLeitura::CabecalhoInvalido)) => {
            erro_json(400, "ADM_INVALID_HEADER", "")
        }
        Ok(Err(FalhaLeitura::CorpoIncompleto)) => erro_json(400, "ADM_INVALID_BODY", ""),
        Err(_) => erro_json(408, "ADM_REQUEST_TIMEOUT", ""),
    };
    let restante = prazo.saturating_sub(inicio.elapsed());
    // Com o prazo total esgotado, `timeout` ainda tenta a escrita uma vez: respostas
    // pequenas (408/504) cabem no buffer sem esperar; se bloquear, devolve `TimedOut`.
    escrever_resposta(&mut conexao, &resposta, restante).await
}

async fn ler_requisicao<S>(conexao: &mut S) -> Result<String, FalhaLeitura>
where
    S: AsyncRead + Unpin,
{
    let mut dados = Vec::new();
    let mut buffer = [0u8; 4096];
    let fim = loop {
        let n = conexao.read(&mut buffer).await?;
        if n == 0 {
            return Err(FalhaLeitura::CabecalhoIncompleto);
        }
        dados.extend_from_slice(&buffer[..n]);
        if let Some(fim) = encontrar(&dados, b"\r\n\r\n") {
            if fim + 4 > MAX_CABECALHO {
                return Err(FalhaLeitura::CabecalhoGrande);
            }
            break fim;
        }
        if dados.len() > MAX_CABECALHO {
            return Err(FalhaLeitura::CabecalhoGrande);
        }
    };
    let headers = String::from_utf8_lossy(&dados[..fim + 4]);
    let tamanho = content_length(&headers)
        .map_err(|_| FalhaLeitura::CabecalhoInvalido)?
        .unwrap_or(0);
    if tamanho > MAX_CORPO {
        return Err(FalhaLeitura::CorpoGrande);
    }
    let alvo = fim + 4 + tamanho;
    if dados.len() > alvo {
        dados.truncate(alvo);
    }
    while dados.len() < alvo {
        let restante = alvo - dados.len();
        let ler = restante.min(buffer.len());
        let n = conexao.read(&mut buffer[..ler]).await?;
        if n == 0 {
            return Err(FalhaLeitura::CorpoIncompleto);
        }
        dados.extend_from_slice(&buffer[..n]);
    }
    Ok(String::from_utf8_lossy(&dados).into_owned())
}

async fn escrever_resposta<S>(
    conexao: &mut S,
    resposta: &Resposta,
    prazo: Duration,
) -> io::Result<()>
where
    S: AsyncWrite + Unpin,
{
    let escrita = async {
        conexao.write_all(resposta.para_wire().as_bytes()).await?;
        conexao.flush().await
    };
    match timeout(prazo, escrita).await {
        Ok(resultado) => resultado,
        Err(_) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "prazo de resposta esgotado",
        )),
    }
}

async fn aceitar_conexoes<F, Fut>(
    listener: TokioTcpListener,
    max_conexoes: usize,
    atender: F,
) -> io::Result<()>
where
    F: Fn(TokioTcpStream) -> Fut + Clone + Send + 'static,
    Fut: Future<Output = io::Result<()>> + Send + 'static,
{
    let vagas = Arc::new(Semaphore::new(max_conexoes));
    loop {
        let vaga = Arc::clone(&vagas)
            .acquire_owned()
            .await
            .expect("semáforo HTTP nunca fecha");
        let (conexao, _) = listener.accept().await?;
        let atender = atender.clone();
        tokio::spawn(async move {
            let _vaga = vaga;
            let _ = atender(conexao).await;
        });
    }
}

/// Escuta `endereco` e atende as rotas do contrato com o pool de [`Banco`].
pub async fn servir_com_banco(
    endereco: &str,
    banco: Banco,
    config: ConfigAuth,
) -> std::io::Result<()> {
    servir_com_banco_e_controle(endereco, banco, config, ClienteControle::indisponivel()).await
}

/// Escuta `endereco` e atende as rotas com pool e cliente de controle.
pub async fn servir_com_banco_e_controle(
    endereco: &str,
    banco: Banco,
    config: ConfigAuth,
    controle: ClienteControle,
) -> std::io::Result<()> {
    let listener = TokioTcpListener::bind(endereco).await?;
    aceitar_conexoes(listener, MAX_CONEXOES_SIMULTANEAS, move |conexao| {
        let banco = banco.clone();
        let config = config.clone();
        let controle = controle.clone();
        async move { atender_com_banco(conexao, banco, config, controle).await }
    })
    .await
}

#[cfg(test)]
mod testes;
