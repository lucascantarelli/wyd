//! Runtime, escritor e fachada síncrona sobre a sessão de rede (`N4`).
//!
//! A fachada [`ConexaoDeRede`] embrulha [`SessaoDeRede`] sobre [`ConexaoTokio`] e
//! executa cada operação no runtime Tokio do chamador. Ela não classifica tempo, taxa
//! nem admissão: essas regras continuam no perfil e na `aplicacao` de `N3`. Existe para
//! que um chamador bloqueante (o listener CPSock) use o mesmo transporte real sem
//! reimplementar timeouts ou contadores.

use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::tcp::OwnedWriteHalf;
use tokio::sync::Mutex;

use crate::adaptador::tokio::servidor::{
    escrever_na_metade_com_prazo, ConexaoTokio, ListenerTokio,
};
use crate::aplicacao::manter_sessao::{FaseSessao, SessaoDeRede};
use crate::error::Erro;
use crate::modelo::perfil::PerfilDeRede;
use crate::porta::metricas::Metricas;
use crate::porta::relogio::Relogio;

/// Runtime Tokio multi-thread compartilhado pelas conexões do adaptador.
#[derive(Clone)]
pub struct RuntimeTokio {
    inner: Arc<tokio::runtime::Runtime>,
}

impl std::fmt::Debug for RuntimeTokio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RuntimeTokio")
    }
}

impl RuntimeTokio {
    /// Cria um runtime multi-thread com I/O e timer habilitados.
    pub fn novo() -> Result<Self, Erro> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        Ok(Self {
            inner: Arc::new(runtime),
        })
    }

    /// Executa um futuro até o fim no runtime; deve ser chamado fora de contexto async.
    pub fn bloquear<F: Future>(&self, futuro: F) -> F::Output {
        self.inner.block_on(futuro)
    }

    /// Envolve um listener padrão no driver Tokio.
    pub fn listener_de_std(&self, listener: std::net::TcpListener) -> Result<ListenerTokio, Erro> {
        let _guarda = self.inner.enter();
        ListenerTokio::de_std(listener)
    }

    /// Envolve um socket padrão e cria a sessão de rede com o perfil e as portas injetadas.
    pub fn conexao_de_std(
        &self,
        stream: std::net::TcpStream,
        perfil: &PerfilDeRede,
        relogio: Arc<dyn Relogio>,
        metricas: Arc<dyn Metricas>,
    ) -> Result<ConexaoDeRede, Erro> {
        let _guarda = self.inner.enter();
        let conexao = ConexaoTokio::de_std(stream)?;
        ConexaoDeRede::nova(conexao, perfil, relogio, metricas, self.clone())
    }
}

/// Escritor clonável e serializado da metade de escrita de uma conexão Tokio.
#[derive(Debug, Clone)]
pub struct EscritorTokio {
    escrita: Arc<Mutex<OwnedWriteHalf>>,
    socket: Arc<std::net::TcpStream>,
    runtime: RuntimeTokio,
    metricas: Arc<dyn Metricas>,
    prazo: Duration,
}

impl EscritorTokio {
    pub(crate) fn de_partes(
        escrita: Arc<Mutex<OwnedWriteHalf>>,
        socket: Arc<std::net::TcpStream>,
        runtime: &RuntimeTokio,
        metricas: Arc<dyn Metricas>,
        prazo: Duration,
    ) -> Self {
        Self {
            escrita,
            socket,
            runtime: runtime.clone(),
            metricas,
            prazo,
        }
    }

    /// Escreve todos os bytes sob o mesmo bloqueio serializado da conexão, usando o prazo
    /// ocioso do perfil. Estouro devolve `Erro::Timeout`, conta timeout/erro e desliga o
    /// socket para não continuar depois de uma escrita parcial.
    pub fn escrever(&self, dados: &[u8]) -> Result<(), Erro> {
        let prazo = self.prazo;
        self.escrever_com_prazo(dados, prazo)
    }

    /// Escreve usando o menor prazo entre o ocioso do perfil e o limite do despacho.
    ///
    /// Usado por chat e broadcast para que um destino que não lê não segure a thread
    /// pelo prazo ocioso inteiro; o estouro desliga o socket como em [`Self::escrever`].
    pub fn escrever_com_limite(&self, dados: &[u8], limite: Duration) -> Result<(), Erro> {
        self.escrever_com_prazo(dados, self.prazo.min(limite))
    }

    fn escrever_com_prazo(&self, dados: &[u8], prazo: Duration) -> Result<(), Erro> {
        let escrita = Arc::clone(&self.escrita);
        let socket = Arc::clone(&self.socket);
        let metricas = Arc::clone(&self.metricas);
        let resultado = self.runtime.bloquear(async move {
            match escrever_na_metade_com_prazo(&escrita, &socket, dados, prazo).await {
                Ok(()) => {
                    metricas.bytes_saida(dados.len() as u64);
                    Ok(())
                }
                Err(erro) => Err(erro),
            }
        });
        if matches!(resultado, Err(Erro::Timeout { .. })) {
            self.metricas.timeout();
            self.metricas.erro();
        }
        resultado
    }

    /// Desliga os dois sentidos do socket; acorda um leitor bloqueado.
    pub fn encerrar(&self) -> std::io::Result<()> {
        self.socket.shutdown(std::net::Shutdown::Both)
    }
}

/// Fachada síncrona de uma sessão de rede sobre TCP real.
#[derive(Debug)]
pub struct ConexaoDeRede {
    sessao: SessaoDeRede<ConexaoTokio>,
    escritor: EscritorTokio,
    runtime: RuntimeTokio,
    endereco_par: Option<SocketAddr>,
}

impl ConexaoDeRede {
    /// Cria a sessão em fase de handshake com o perfil e as portas recebidos.
    pub fn nova(
        conexao: ConexaoTokio,
        perfil: &PerfilDeRede,
        relogio: Arc<dyn Relogio>,
        metricas: Arc<dyn Metricas>,
        runtime: RuntimeTokio,
    ) -> Result<Self, Erro> {
        let prazo_escrita = Duration::from_millis(perfil.timeout_ocioso_ms);
        let escritor = conexao.escritor(&runtime, Arc::clone(&metricas), prazo_escrita);
        let endereco_par = conexao.peer_addr().ok();
        let sessao = SessaoDeRede::nova(conexao, perfil, relogio, metricas)?;
        Ok(Self {
            sessao,
            escritor,
            runtime,
            endereco_par,
        })
    }

    /// Escritor clonável para respostas e empurrões de outra thread.
    #[must_use]
    pub fn escritor(&self) -> EscritorTokio {
        self.escritor.clone()
    }

    /// Fase observável corrente da sessão.
    #[must_use]
    pub fn fase(&self) -> FaseSessao {
        self.sessao.fase()
    }

    /// Marca o handshake como concluído e renova o prazo ocioso.
    pub fn autenticar(&mut self) -> Result<(), Erro> {
        self.sessao.autenticar()
    }

    /// Consome uma ficha do balde de taxa ou recusa com `RateLimited`.
    pub fn consumir_taxa(&mut self) -> Result<(), Erro> {
        self.sessao.consumir_taxa()
    }

    /// Reinicia a contagem de ociosidade da sessão autenticada.
    pub fn renovar_ociosidade(&mut self) {
        self.sessao.renovar_ociosidade();
    }

    /// Lê com o prazo da fase corrente, contando bytes e recusa de perfil.
    pub fn ler(&mut self, destino: &mut [u8]) -> Result<usize, Erro> {
        let Self {
            sessao, runtime, ..
        } = self;
        runtime.bloquear(sessao.ler(destino))
    }

    /// Lê exatamente `destino.len()` bytes; EOF antes do fim vira erro de I/O.
    pub fn ler_exato(&mut self, destino: &mut [u8]) -> Result<(), Erro> {
        let mut lidos = 0;
        while lidos < destino.len() {
            let n = self.ler(&mut destino[lidos..])?;
            if n == 0 {
                return Err(Erro::Io(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "conexão encerrada antes do bloco",
                )));
            }
            lidos += n;
        }
        Ok(())
    }

    /// Lê com prazo explícito sem classificar o estouro como recusa de perfil.
    pub fn ler_com_prazo(&mut self, destino: &mut [u8], prazo: Duration) -> Result<usize, Erro> {
        let Self {
            sessao, runtime, ..
        } = self;
        runtime.bloquear(sessao.ler_com_prazo(destino, prazo))
    }

    /// Escreve todos os bytes pela mesma metade serializada do `EscritorTokio`,
    /// com o prazo ocioso do perfil.
    pub fn escrever(&mut self, dados: &[u8]) -> Result<(), Erro> {
        self.escritor.escrever(dados)
    }

    /// Encerra o sentido de escrita do transporte.
    pub fn encerrar(&mut self) -> Result<(), Erro> {
        let Self {
            sessao, runtime, ..
        } = self;
        runtime.bloquear(sessao.encerrar())
    }

    /// Endereço do par, quando o socket ainda está ligado.
    pub fn peer_addr(&self) -> Result<SocketAddr, Erro> {
        self.endereco_par.ok_or_else(|| {
            Erro::Io(std::io::Error::new(
                std::io::ErrorKind::NotConnected,
                "conexão sem endereço de par",
            ))
        })
    }
}
