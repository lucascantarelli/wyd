//! Composição do processo de canal sobre Tokio (`WYDSRV-F1`).
//!
//! Um listener de canal, uma fila de entrega limitada, o motor do `wyd-core` e um `watch` de
//! parada. O listener aqui é o **harness de composição**; ele não é o `EPROD`/CPSock e não
//! interpreta bytes de jogo. No shutdown, o accept para, as conexões em voo são aguardadas e a
//! fila pendente é drenada — o resumo prova as três coisas.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinSet;
use wyd_core::scene::Cena;
use wyd_core::tick::Simulacao;

use crate::dominio::canal::Canal;

/// Erro de composição.
#[derive(Debug)]
pub enum Erro {
    /// Bind ou leitura do socket.
    Io(std::io::Error),
    /// Capacidade inválida da fila.
    FilaInvalida,
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "E_IO: {e}"),
            Self::FilaInvalida => write!(f, "E_QUEUE: capacidade invalida"),
        }
    }
}

impl std::error::Error for Erro {}

impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Motor determinístico do canal: uma `Simulacao` do `wyd-core` ligada ao processo.
#[derive(Debug)]
pub struct MotorDoCanal {
    simulacao: Simulacao,
}

impl MotorDoCanal {
    /// Cria o motor do canal e aplica o tick de inicialização.
    ///
    /// A cena fica vazia (0×0) até o catálogo de mapas do `wyd-db` abrir: o core é ligado ao
    /// processo sem inventar mapa ou regra de jogo (`LCORE-01`, `S5`).
    #[must_use]
    pub fn do_canal(canal: &Canal) -> Self {
        let semente = ((canal.group_id().max(0) as u64) << 8) | (canal.channel().max(0) as u64);
        let nome = format!("canal-{}-{}", canal.group_id(), canal.channel());
        let mut simulacao = Simulacao::nova(semente, Cena::nova(nome, 0, 0));
        simulacao.avancar();
        Self { simulacao }
    }

    /// Aplica um tick e devolve o número dele.
    pub fn avancar(&mut self) -> u64 {
        self.simulacao.avancar()
    }

    /// Ticks já aplicados.
    #[must_use]
    pub fn ticks(&self) -> u64 {
        self.simulacao.tick()
    }

    /// Resumo determinístico do estado do core.
    #[must_use]
    pub fn resumo(&self) -> String {
        self.simulacao.resumo()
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
        }
    }
    drop(listener);
    while tarefas.join_next().await.is_some() {}
    let drenados = fila.drenar().len();
    Ok(Resumo {
        conexoes,
        drenados,
        ticks: motor.ticks(),
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use tokio::io::AsyncWriteExt;

    fn motor() -> MotorDoCanal {
        MotorDoCanal::do_canal(&Canal::novo(1, 1).expect("canal"))
    }

    #[test]
    fn motor_do_canal_roda_o_tick_do_core_e_e_deterministico() {
        let canal = Canal::novo(1, 1).expect("canal");
        let mut primeiro = MotorDoCanal::do_canal(&canal);
        let mut segundo = MotorDoCanal::do_canal(&Canal::novo(1, 1).expect("canal"));
        assert_eq!(primeiro.ticks(), 1);
        assert_eq!(primeiro.avancar(), 2);
        assert_eq!(segundo.avancar(), 2);
        assert_eq!(primeiro.resumo(), segundo.resumo());
        assert!(primeiro.resumo().starts_with("tick=2;"));
        assert_ne!(
            primeiro.resumo(),
            MotorDoCanal::do_canal(&Canal::novo(1, 2).expect("canal")).resumo()
        );
    }

    #[tokio::test]
    async fn shutdown_drena_e_restart_sobe_de_novo() {
        let fila = Arc::new(FilaEntrega::nova(8).unwrap());
        let (parar, receptor) = watch::channel(false);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let servidor = tokio::spawn({
            let fila = Arc::clone(&fila);
            async move { executar_em(listener, fila, motor(), receptor).await }
        });
        let mut cliente = tokio::net::TcpStream::connect(endereco).await.unwrap();
        cliente.write_all(b"ping").await.unwrap();
        drop(cliente);
        tokio::time::timeout(Duration::from_secs(5), async {
            while fila.pendentes() < 1 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        parar.send(true).unwrap();
        let resumo = servidor.await.unwrap().unwrap();
        assert_eq!(resumo.conexoes, 1);
        assert_eq!(resumo.drenados, 1);
        assert_eq!(resumo.ticks, 2);
        assert_eq!(fila.pendentes(), 0);

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (parar2, receptor2) = watch::channel(false);
        let servidor2 = tokio::spawn({
            let fila = Arc::clone(&fila);
            async move { executar_em(listener, fila, motor(), receptor2).await }
        });
        parar2.send(true).unwrap();
        let segundo = servidor2.await.unwrap().unwrap();
        assert_eq!(segundo.conexoes, 0);
        assert_eq!(segundo.ticks, 1);
    }

    #[test]
    fn fila_recusa_overflow_e_capacidade_zero() {
        let fila = FilaEntrega::nova(1).unwrap();
        assert!(fila.enfileirar(Evento {
            conexao: 1,
            bytes: 1
        }));
        assert!(!fila.enfileirar(Evento {
            conexao: 2,
            bytes: 1
        }));
        assert!(FilaEntrega::nova(0).is_err());
        assert_eq!(fila.capacidade(), 1);
    }
}
