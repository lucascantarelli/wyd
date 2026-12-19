//! Listener TLS do controle administrativo (`ADR-OPS-0022`).
//!
//! O controle só aceita conexão depois de handshake TLS 1.3 com certificado de cliente
//! emitido pela CA interna. Sem certificado válido não há HTTP e nada entra na fila; o
//! token `WYD_SERVER_CONTROL_TOKEN` continua autorizando o comando depois do handshake.

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::server::WebPkiClientVerifier;
use rustls::{RootCertStore, ServerConfig};
use tokio::io::{
    AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader,
};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use super::controle::{Controle, MAX_CORPO};
use super::saude::Resposta;
use super::{MAX_CABECALHO, PRAZO_HTTP};

const PRAZO_HANDSHAKE: Duration = Duration::from_secs(5);

/// Carrega certificado/chave do servidor e CA dos clientes e monta a configuração TLS 1.3.
#[allow(deprecated)] // `ring` é o provedor escolhido no workspace; o aviso de PQ é do backend.
pub fn carregar_configuracao(
    caminho_certificado: &Path,
    caminho_chave: &Path,
    caminho_ca: &Path,
) -> io::Result<Arc<ServerConfig>> {
    let certificados = certificados_de(caminho_certificado)?;
    let chave = PrivateKeyDer::from_pem_file(caminho_chave).map_err(|erro| {
        invalid_data(format!(
            "chave PEM invalida em {}: {erro}",
            caminho_chave.display()
        ))
    })?;
    let mut raizes = RootCertStore::empty();
    for certificado in certificados_de(caminho_ca)? {
        raizes.add(certificado).map_err(|erro| {
            invalid_data(format!("CA invalida em {}: {erro}", caminho_ca.display()))
        })?;
    }
    if raizes.is_empty() {
        return Err(invalid_data(format!(
            "CA vazia em {}",
            caminho_ca.display()
        )));
    }
    let provedor = Arc::new(rustls::crypto::ring::default_provider());
    let verificador =
        WebPkiClientVerifier::builder_with_provider(Arc::new(raizes), Arc::clone(&provedor))
            .build()
            .map_err(|erro| invalid_data(format!("verificador de cliente invalido: {erro}")))?;
    let configuracao = ServerConfig::builder_with_provider(provedor)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|erro| invalid_data(format!("TLS 1.3 indisponivel: {erro}")))?
        .with_client_cert_verifier(verificador)
        .with_single_cert(certificados, chave)
        .map_err(|erro| {
            invalid_data(format!(
                "certificado ou chave do servidor invalidos: {erro}"
            ))
        })?;
    Ok(Arc::new(configuracao))
}

fn certificados_de(caminho: &Path) -> io::Result<Vec<CertificateDer<'static>>> {
    let iterador = CertificateDer::pem_file_iter(caminho).map_err(|erro| {
        invalid_data(format!(
            "certificado PEM invalido em {}: {erro}",
            caminho.display()
        ))
    })?;
    let certificados = iterador.collect::<Result<Vec<_>, _>>().map_err(|erro| {
        invalid_data(format!(
            "certificado PEM invalido em {}: {erro}",
            caminho.display()
        ))
    })?;
    if certificados.is_empty() {
        return Err(invalid_data(format!(
            "nenhum certificado em {}",
            caminho.display()
        )));
    }
    Ok(certificados)
}

fn invalid_data(mensagem: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, mensagem)
}

/// Atende um listener TCP já aberto com TLS 1.3 e certificado de cliente obrigatório.
///
/// Bloqueia até o listener falhar; cada conexão é aceita em tarefa própria do runtime local.
pub fn servir_listener(
    listener: std::net::TcpListener,
    configuracao: Arc<ServerConfig>,
    controle: Arc<Controle>,
) -> io::Result<()> {
    listener.set_nonblocking(true)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        let listener = TcpListener::from_std(listener)?;
        let aceitador = TlsAcceptor::from(configuracao);
        loop {
            let Ok((conexao, _)) = listener.accept().await else {
                continue;
            };
            let aceitador = aceitador.clone();
            let controle = Arc::clone(&controle);
            tokio::spawn(async move {
                let Ok(Ok(fluxo)) =
                    tokio::time::timeout(PRAZO_HANDSHAKE, aceitador.accept(conexao)).await
                else {
                    return;
                };
                let _ = tokio::time::timeout(PRAZO_HTTP, atender(fluxo, &controle)).await;
            });
        }
    })
}

async fn atender<S>(fluxo: S, controle: &Controle) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut leitor = BufReader::new(fluxo);
    let resposta = match ler_pedido(&mut leitor).await? {
        Leitura::Vazia => return Ok(()),
        Leitura::CorpoGrande => Resposta {
            status: 413,
            corpo: String::from("{\"erro\":\"corpo_grande\"}"),
        },
        Leitura::Pedido(bruto) => controle.atender(&bruto),
    };
    let escritor = leitor.get_mut();
    escritor.write_all(resposta.para_wire().as_bytes()).await?;
    escritor.flush().await
}

enum Leitura {
    Pedido(String),
    CorpoGrande,
    Vazia,
}

async fn ler_pedido<R>(leitor: &mut R) -> io::Result<Leitura>
where
    R: AsyncBufRead + Unpin,
{
    let mut bruto = Vec::new();
    loop {
        let mut linha = Vec::new();
        let lidos = leitor.read_until(b'\n', &mut linha).await?;
        if lidos == 0 {
            return Ok(Leitura::Vazia);
        }
        bruto.extend_from_slice(&linha);
        if linha == b"\r\n" || linha == b"\n" {
            break;
        }
        if bruto.len() > MAX_CABECALHO {
            return Ok(Leitura::Vazia);
        }
    }
    let texto = String::from_utf8_lossy(&bruto);
    let tamanho = texto
        .lines()
        .find_map(|linha| {
            let (nome, valor) = linha.split_once(':')?;
            nome.trim()
                .eq_ignore_ascii_case("content-length")
                .then(|| valor.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);
    if tamanho > MAX_CORPO {
        return Ok(Leitura::CorpoGrande);
    }
    if tamanho > 0 {
        let mut corpo = vec![0u8; tamanho];
        leitor.read_exact(&mut corpo).await?;
        bruto.extend_from_slice(&corpo);
    }
    Ok(Leitura::Pedido(
        String::from_utf8_lossy(&bruto).into_owned(),
    ))
}
