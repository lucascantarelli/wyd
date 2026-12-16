//! Sistemas do tick, um por arquivo (`C3`).
//!
//! Cada sistema recebe o [`ContextoDoSistema`], registra o próprio passo na ordem do tick
//! e devolve um [`ErroDoSistema`] quando a entrada não permite aplicar a regra. O
//! orquestrador em `aplicacao/tick.rs` captura o erro, continua o lote e guarda o
//! registro para consulta; nenhuma falha de um sistema interrompe os seguintes.

pub mod combate;
pub mod entrada;
pub mod habilidade;
pub mod ia;
pub mod movimento;
pub mod saida;

use crate::dominio::cena::Cena;
use crate::modelo::id::EntityId;
use crate::modelo::mundo::Mundo;
use crate::modelo::sorteio::Sorteio;
use crate::porta::eventos::{Evento, PortaDeEventos};
use crate::porta::relogio::Relogio;

/// Nome estável de um sistema na ordem do tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NomeDoSistema {
    /// Consome o sorteio do tick.
    Entrada,
    /// Aplica deslocamento e limite da cena.
    Movimento,
    /// Ponto reservado ao combate na ordem do tick.
    Combate,
    /// Ponto reservado à habilidade na ordem do tick.
    Habilidade,
    /// Ponto reservado à IA na ordem do tick.
    Ia,
    /// Fecha o tick.
    Saida,
}

/// Ordem fixa dos sistemas em cada tick.
pub const ORDEM_DOS_SISTEMAS: [NomeDoSistema; 6] = [
    NomeDoSistema::Entrada,
    NomeDoSistema::Movimento,
    NomeDoSistema::Combate,
    NomeDoSistema::Habilidade,
    NomeDoSistema::Ia,
    NomeDoSistema::Saida,
];

/// Erro devolvido por um sistema sem derrubar o tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoSistema {
    /// A soma da posição com o deslocamento não cabe em `i32`.
    DeslocamentoInvalido {
        /// Entidade cuja soma estourou.
        entidade: EntityId,
    },
}

/// Erro de um sistema associado ao nome dele no lote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroRegistrado {
    /// Sistema que devolveu o erro.
    pub sistema: NomeDoSistema,
    /// Erro tipado devolvido pelo sistema.
    pub erro: ErroDoSistema,
}

/// Estado de trabalho compartilhado pelos sistemas de um tick.
pub struct ContextoDoSistema<'a> {
    cena: &'a Cena,
    mundo: &'a mut Mundo,
    sorteio: &'a mut Sorteio,
    relogio: &'a dyn Relogio,
    eventos: &'a mut dyn PortaDeEventos,
    passos: Vec<NomeDoSistema>,
    erros: Vec<ErroRegistrado>,
    instante: Option<u64>,
}

impl<'a> ContextoDoSistema<'a> {
    /// Cria o contexto de um tick com as portas injetadas pelo chamador.
    pub(crate) fn novo(
        cena: &'a Cena,
        mundo: &'a mut Mundo,
        sorteio: &'a mut Sorteio,
        relogio: &'a dyn Relogio,
        eventos: &'a mut dyn PortaDeEventos,
    ) -> Self {
        Self {
            cena,
            mundo,
            sorteio,
            relogio,
            eventos,
            passos: Vec::new(),
            erros: Vec::new(),
            instante: None,
        }
    }

    /// Cena do tick.
    pub fn cena(&self) -> &Cena {
        self.cena
    }

    /// Mundo em memória, somente leitura.
    pub fn mundo(&self) -> &Mundo {
        self.mundo
    }

    /// Mundo em memória, mutável pelos sistemas.
    pub fn mundo_mut(&mut self) -> &mut Mundo {
        self.mundo
    }

    /// Consome o próximo valor do sorteio.
    pub(crate) fn sortear(&mut self) -> u64 {
        self.sorteio.proximo()
    }

    /// Lê o relógio injetado uma vez e guarda o instante do tick.
    pub(crate) fn ler_relogio(&mut self) {
        self.instante = Some(self.relogio.agora_ms());
    }

    /// Publica um evento pela porta de eventos.
    pub(crate) fn publicar_evento(&mut self, evento: Evento) {
        self.eventos.publicar(evento);
    }

    /// Registra que o sistema iniciou a execução neste tick.
    pub(crate) fn marcar_passo(&mut self, sistema: NomeDoSistema) {
        self.passos.push(sistema);
    }

    /// Guarda um erro devolvido por um sistema para o fim do tick.
    pub(crate) fn registrar_erro(&mut self, sistema: NomeDoSistema, erro: ErroDoSistema) {
        self.erros.push(ErroRegistrado { sistema, erro });
    }

    /// Devolve os passos executados, os erros registrados e o instante lido no tick.
    pub(crate) fn em_registro(self) -> (Vec<NomeDoSistema>, Vec<ErroRegistrado>, Option<u64>) {
        (self.passos, self.erros, self.instante)
    }
}

/// Resultado de um sistema do tick.
pub type ResultadoDoSistema = Result<(), ErroDoSistema>;

/// Executa o sistema `nome` sobre o contexto do tick.
pub(crate) fn executar(nome: NomeDoSistema, ctx: &mut ContextoDoSistema<'_>) -> ResultadoDoSistema {
    match nome {
        NomeDoSistema::Entrada => entrada::executar(ctx),
        NomeDoSistema::Movimento => movimento::executar(ctx),
        NomeDoSistema::Combate => combate::executar(ctx),
        NomeDoSistema::Habilidade => habilidade::executar(ctx),
        NomeDoSistema::Ia => ia::executar(ctx),
        NomeDoSistema::Saida => saida::executar(ctx),
    }
}
