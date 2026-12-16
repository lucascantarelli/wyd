//! Composição do processo de canal sobre Tokio (`WYDSRV-F1`).
//!
//! Um listener de canal, uma fila de entrega limitada, o motor do `wyd-core` e um `watch` de
//! parada. O listener aqui é o **harness de composição**; ele não é o `EPROD`/CPSock e não
//! interpreta bytes de jogo. No shutdown, o accept para, as conexões em voo são aguardadas e a
//! fila pendente é drenada — o resumo prova as três coisas.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinSet;
use wyd_core::adaptador::memoria::barramento::BarramentoEmMemoria;
use wyd_core::adaptador::memoria::relogio::RelogioEmMemoria;
use wyd_core::modelo::atributos::Entidade;
use wyd_core::modelo::id::EntityId;
use wyd_core::porta::persistencia::{FalhaDePersistencia, PortaDePersistencia};
use wyd_core::scene::Cena;
use wyd_core::tick::Simulacao;

use crate::dominio::canal::Canal;
use crate::porta::checkpoint::{CheckpointDeSessao, RelatorioCheckpoint};

/// Erro de composição.
#[derive(Debug)]
pub enum Erro {
    /// Bind ou leitura do socket.
    Io(std::io::Error),
    /// Capacidade inválida da fila.
    FilaInvalida,
    /// Falha do checkpoint explícito no release da sessão.
    Persistencia(Vec<FalhaDePersistencia>),
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "E_IO: {e}"),
            Self::FilaInvalida => write!(f, "E_QUEUE: capacidade invalida"),
            Self::Persistencia(falhas) => {
                write!(f, "E_PERSIST: {} falha(s) no checkpoint", falhas.len())
            }
        }
    }
}

impl std::error::Error for Erro {}

impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Motor determinístico do canal: uma `Simulacao` do `wyd-core` compartilhada pelo processo.
#[derive(Debug, Clone)]
pub struct MotorDoCanal {
    simulacao: Arc<Mutex<Simulacao>>,
}

impl MotorDoCanal {
    /// Cria o motor do canal e aplica o tick de inicialização.
    ///
    /// A cena fica vazia (0×0) até o catálogo de mapas do `wyd-db` abrir: o core é ligado ao
    /// processo sem inventar mapa ou regra de jogo (`LCORE-01`, `S5`).
    #[must_use]
    pub fn do_canal(canal: &Canal) -> Self {
        let (semente, nome) = semente_e_nome(canal);
        Self::iniciar(Simulacao::nova(semente, Cena::nova(nome, 0, 0)))
    }

    /// Cria o motor com a persistência injetada no checkpoint explícito de release; o tick só altera memória.
    #[must_use]
    pub fn com_persistencia(
        canal: &Canal,
        persistencia: impl PortaDePersistencia + Send + 'static,
    ) -> Self {
        let (semente, nome) = semente_e_nome(canal);
        Self::iniciar(Simulacao::com_portas(
            semente,
            Cena::nova(nome, 0, 0),
            BarramentoEmMemoria::novo(),
            persistencia,
            RelogioEmMemoria::novo(),
        ))
    }

    fn iniciar(simulacao: Simulacao) -> Self {
        let mut motor = Self {
            simulacao: Arc::new(Mutex::new(simulacao)),
        };
        motor.avancar();
        motor
    }

    fn simulacao(&self) -> MutexGuard<'_, Simulacao> {
        self.simulacao
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Grava o checkpoint explícito (`LCORE-02`) no release da sessão.
    ///
    /// Mundo vazio é no-op no próprio `Simulacao::checkpoint`; a porta não é chamada.
    pub fn liberar_sessao(&self) -> Result<(), Vec<FalhaDePersistencia>> {
        self.checkpoint_do_mundo().map(|_| ())
    }

    fn checkpoint_do_mundo(&self) -> Result<RelatorioCheckpoint, Vec<FalhaDePersistencia>> {
        let mut simulacao = self.simulacao();
        let gravadas = simulacao.mundo().iter().count();
        simulacao
            .checkpoint()
            .map(|()| RelatorioCheckpoint { gravadas })
    }

    /// Aplica um tick, consome os eventos do barramento em memória e devolve o número dele.
    pub fn avancar(&mut self) -> u64 {
        let mut simulacao = self.simulacao();
        let tick = simulacao.avancar();
        let _ = simulacao.drenar_eventos();
        tick
    }

    /// Ticks já aplicados.
    #[must_use]
    pub fn ticks(&self) -> u64 {
        self.simulacao().tick()
    }

    /// Resumo determinístico do estado do core.
    #[must_use]
    pub fn resumo(&self) -> String {
        self.simulacao().resumo()
    }

    /// Insere uma entidade no mundo compartilhado do canal e devolve o identificador.
    #[must_use]
    pub fn spawn(&self, entidade: Entidade) -> EntityId {
        let mut simulacao = self.simulacao();
        simulacao.mundo_mut().spawn(entidade)
    }
}

fn semente_e_nome(canal: &Canal) -> (u64, String) {
    let semente = ((canal.group_id().max(0) as u64) << 8) | (canal.channel().max(0) as u64);
    let nome = format!("canal-{}-{}", canal.group_id(), canal.channel());
    (semente, nome)
}

impl CheckpointDeSessao for MotorDoCanal {
    fn executar(&self) -> Result<RelatorioCheckpoint, Vec<FalhaDePersistencia>> {
        self.checkpoint_do_mundo()
    }
}

/// Evento entregue ao consumidor do canal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evento {
    /// Identificador local da conexão.
    pub conexao: u64,
    /// Bytes recebidos.
    pub bytes: u64,
}

/// Fila de entrega limitada; overflow é recusado, nunca cresce sem teto.
#[derive(Debug)]
pub struct FilaEntrega {
    capacidade: usize,
    itens: Mutex<VecDeque<Evento>>,
}

impl FilaEntrega {
    /// Cria a fila com capacidade positiva.
    pub fn nova(capacidade: usize) -> Result<Self, Erro> {
        if capacidade == 0 {
            return Err(Erro::FilaInvalida);
        }
        Ok(Self {
            capacidade,
            itens: Mutex::new(VecDeque::with_capacity(capacidade)),
        })
    }

    /// Enfileira um evento; `false` significa fila cheia.
    pub fn enfileirar(&self, evento: Evento) -> bool {
        let Ok(mut itens) = self.itens.lock() else {
            return false;
        };
        if itens.len() >= self.capacidade {
            return false;
        }
        itens.push_back(evento);
        true
    }

    /// Drena todos os eventos pendentes.
    pub fn drenar(&self) -> Vec<Evento> {
        let Ok(mut itens) = self.itens.lock() else {
            return Vec::new();
        };
        itens.drain(..).collect()
    }

    /// Itens pendentes.
    pub fn pendentes(&self) -> usize {
        self.itens.lock().map(|itens| itens.len()).unwrap_or(0)
    }

    /// Capacidade.
    pub fn capacidade(&self) -> usize {
        self.capacidade
    }
}

/// Resultado do ciclo de vida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumo {
    /// Conexões aceitas.
    pub conexoes: u64,
    /// Eventos drenados no shutdown.
    pub drenados: usize,
    /// Ticks do core aplicados no canal.
    pub ticks: u64,
}

/// Executa até o `watch` virar `true`; drena a fila antes de retornar.
pub async fn executar_em(
    listener: TcpListener,
    fila: Arc<FilaEntrega>,
    mut motor: MotorDoCanal,
    mut parar: watch::Receiver<bool>,
) -> Result<Resumo, Erro> {
    let mut tarefas = JoinSet::new();
    let mut conexoes = 0u64;
    let mut falha = None;
    loop {
        if *parar.borrow() {
            break;
        }
        tokio::select! {
            mudou = parar.changed() => {
                if mudou.is_err() || *parar.borrow() {
                    break;
                }
            }
            aceito = listener.accept() => {
                let (mut stream, _) = aceito?;
                conexoes += 1;
                motor.avancar();
                let fila = Arc::clone(&fila);
                let id = conexoes;
                tarefas.spawn(async move {
                    let mut buf = [0u8; 4096];
                    let lido = tokio::time::timeout(
                        Duration::from_secs(2),
                        tokio::io::AsyncReadExt::read(&mut stream, &mut buf),
                    )
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or(0);
                    let _ = fila.enfileirar(Evento {
                        conexao: id,
                        bytes: lido as u64,
                    });
                });
            }
            concluida = tarefas.join_next(), if !tarefas.is_empty() => {
                if concluida.is_some() {
                    if let Err(falhas) = motor.liberar_sessao() {
                        falha = Some(falhas);
                        break;
                    }
                }
            }
        }
    }
    drop(listener);
    while tarefas.join_next().await.is_some() {
        if let Err(falhas) = motor.liberar_sessao() {
            falha.get_or_insert(falhas);
        }
    }
    let drenados = fila.drenar().len();
    if let Some(falhas) = falha {
        return Err(Erro::Persistencia(falhas));
    }
    Ok(Resumo {
        conexoes,
        drenados,
        ticks: motor.ticks(),
    })
}

mod mundo;
#[cfg(test)]
mod testes;
