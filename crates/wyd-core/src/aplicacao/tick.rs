//! Orquestração do tick determinístico (`C3`/`C4`).
//!
//! Um tick executa os sistemas na ordem fixa de [`ORDEM_DOS_SISTEMAS`]: entrada,
//! movimento, combate, habilidade, IA e saída. O estado completo — tick, estado do
//! sorteio e mundo — continua com resumo textual determinístico, e o teste de regressão
//! compara esse resumo. Erro de um sistema é registrado no lote e não interrompe os
//! sistemas seguintes.
//!
//! As portas de eventos, persistência e relógio entram por [`Simulacao::com_portas`];
//! [`Simulacao::nova`] usa os adaptadores em memória para preservar a API e o
//! determinismo sem relógio real. Em cada tick, `entrada` lê o relógio uma vez e `saida`
//! publica o evento `tick`, sem gravar persistência (`LCORE-02`: sem checkpoint periódico).
//! O checkpoint é explícito em [`Simulacao::checkpoint`], no release da sessão. Sem `sleep`
//! e sem I/O de sistema.

use std::fmt::{self, Write as _};

use crate::adaptador::memoria::barramento::BarramentoEmMemoria;
use crate::adaptador::memoria::relogio::RelogioEmMemoria;
use crate::adaptador::memoria::repositorio::RepositorioEmMemoria;
use crate::dominio::cena::Cena;
use crate::modelo::mundo::Mundo;
use crate::porta::eventos::{Evento, PortaDeEventos};
use crate::porta::persistencia::{FalhaDePersistencia, PortaDePersistencia};
use crate::porta::relogio::Relogio;
use crate::sistema::{self, ContextoDoSistema, ErroRegistrado, NomeDoSistema, ORDEM_DOS_SISTEMAS};

pub use crate::modelo::sorteio::Sorteio;

/// Simulação: cena, mundo, sorteio, portas injetadas, contador de tick e registro do último lote.
pub struct Simulacao {
    cena: Cena,
    mundo: Mundo,
    sorteio: Sorteio,
    eventos: Box<dyn PortaDeEventos + Send>,
    persistencia: Box<dyn PortaDePersistencia + Send>,
    relogio: Box<dyn Relogio + Send>,
    tick: u64,
    ultima_ordem: Vec<NomeDoSistema>,
    ultimos_erros: Vec<ErroRegistrado>,
    ultimo_instante: Option<u64>,
}

impl fmt::Debug for Simulacao {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Simulacao")
            .field("cena", &self.cena)
            .field("mundo", &self.mundo)
            .field("sorteio", &self.sorteio)
            .field("tick", &self.tick)
            .field("ultimo_instante", &self.ultimo_instante)
            .finish_non_exhaustive()
    }
}

impl Simulacao {
    /// Cria a simulação vazia com os adaptadores em memória (eventos, persistência e relógio zero).
    pub fn nova(semente: u64, cena: Cena) -> Self {
        Self::com_portas(
            semente,
            cena,
            BarramentoEmMemoria::novo(),
            RepositorioEmMemoria::novo(),
            RelogioEmMemoria::novo(),
        )
    }

    /// Cria a simulação vazia com as portas e o relógio injetados pelo chamador.
    ///
    /// As implementações precisam ser `Send + 'static`: o `wyd-server` move o motor
    /// entre threads ao servir um canal.
    pub fn com_portas(
        semente: u64,
        cena: Cena,
        eventos: impl PortaDeEventos + Send + 'static,
        persistencia: impl PortaDePersistencia + Send + 'static,
        relogio: impl Relogio + Send + 'static,
    ) -> Self {
        Self {
            cena,
            mundo: Mundo::new(),
            sorteio: Sorteio::novo(semente),
            eventos: Box::new(eventos),
            persistencia: Box::new(persistencia),
            relogio: Box::new(relogio),
            tick: 0,
            ultima_ordem: Vec::new(),
            ultimos_erros: Vec::new(),
            ultimo_instante: None,
        }
    }

    /// Cena da simulação.
    pub fn cena(&self) -> &Cena {
        &self.cena
    }

    /// Mundo em memória.
    pub fn mundo(&self) -> &Mundo {
        &self.mundo
    }

    /// Mundo mutável — spawn e despawn acontecem fora do tick.
    pub fn mundo_mut(&mut self) -> &mut Mundo {
        &mut self.mundo
    }

    /// Quantidade de ticks já aplicados.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Sistemas executados no último tick, na ordem real de execução.
    #[must_use]
    pub fn ordem_do_ultimo_tick(&self) -> &[NomeDoSistema] {
        &self.ultima_ordem
    }

    /// Erros registrados no último tick, sem interromper o lote.
    #[must_use]
    pub fn erros_do_ultimo_tick(&self) -> &[ErroRegistrado] {
        &self.ultimos_erros
    }

    /// Instante em milissegundos lido pelo relógio no último tick; `None` antes do primeiro tick.
    #[must_use]
    pub fn instante_do_ultimo_tick(&self) -> Option<u64> {
        self.ultimo_instante
    }

    /// Drena os eventos publicados pelas portas desde a última drenagem, em ordem FIFO.
    pub fn drenar_eventos(&mut self) -> Vec<Evento> {
        self.eventos.drenar()
    }

    /// Grava o checkpoint explícito das entidades no release da sessão (`LCORE-02`).
    ///
    /// O tick nunca chama esta operação. As entidades são salvas em ordem determinística
    /// de identificador; uma falha vira item de `Err` sem impedir as gravações seguintes.
    pub fn checkpoint(&mut self) -> Result<(), Vec<FalhaDePersistencia>> {
        let mut falhas = Vec::new();
        for (id, entidade) in self.mundo.iter() {
            if let Err(motivo) = self.persistencia.salvar(id, *entidade) {
                falhas.push(FalhaDePersistencia {
                    entidade: id,
                    motivo,
                });
            }
        }
        if falhas.is_empty() {
            Ok(())
        } else {
            Err(falhas)
        }
    }

    /// Aplica um tick e devolve o número dele.
    pub fn avancar(&mut self) -> u64 {
        self.tick += 1;
        let (ordem, erros, instante) = {
            let mut ctx = ContextoDoSistema::novo(
                &self.cena,
                &mut self.mundo,
                &mut self.sorteio,
                &*self.relogio,
                &mut *self.eventos,
            );
            for nome in ORDEM_DOS_SISTEMAS {
                if let Err(erro) = sistema::executar(nome, &mut ctx) {
                    ctx.registrar_erro(nome, erro);
                }
            }
            ctx.em_registro()
        };
        self.ultima_ordem = ordem;
        self.ultimos_erros = erros;
        self.ultimo_instante = instante;
        self.tick
    }

    /// Resumo textual do estado completo, determinístico para a mesma entrada.
    pub fn resumo(&self) -> String {
        let mut saida = String::new();
        let _ = write!(
            saida,
            "tick={};sorteio={};mundo={}",
            self.tick,
            self.sorteio.estado(),
            self.mundo.resumo()
        );
        saida
    }
}
