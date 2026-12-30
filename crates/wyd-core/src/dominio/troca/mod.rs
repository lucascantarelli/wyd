//! Regra pura da troca entre jogadores (`G-06`): pedido com expiração,
//! oferta, duas confirmações sobre a mesma versão, cancelamento e montagem do
//! plano atômico de inventário/ouro. O fio `MSG_Trade` fica fora até a captura
//! A1; esta regra é exercitada contra a porta de domínio.

use crate::modelo::id::SessionId;

/// Quantidade de slots da mochila (`Carry[64]`).
pub const SLOTS_DE_MOCHILA: usize = 64;
/// Validade do pedido de troca em milissegundos.
pub const PRAZO_PEDIDO_MS: u64 = 30_000;
/// Janela da sessão aberta para ofertar e confirmar.
pub const JANELA_DE_TROCA_MS: u64 = 60_000;
/// Bit persistido em `ItemResumo.flags` que marca item preso/vinculado; `H`
/// até a captura confirmar o valor do 7662.
pub const FLAG_ITEM_PRESO: i32 = 1;

/// Recusa tipada de uma operação de troca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroDeTroca {
    /// Sessão de troca inválida, encerrada ou expirada.
    SessaoInvalida,
    /// A sessão informada não pertence ao participante.
    ParticipanteInvalido,
    /// Pedido para si mesmo ou personagem já ocupa outra troca.
    JaEmTroca,
    /// Não há pedido pendente desse remetente para o alvo.
    PedidoInvalido,
    /// Oferta com item ausente, preso, duplicado, fora da mochila ou ouro acima do saldo.
    OfertaInvalida,
    /// Gasto de moeda recusado porque parte do saldo está reservada em uma troca ativa.
    MoedaReservada,
    /// O outro lado não tem espaço para receber os itens ofertados.
    SemEspaco,
    /// Estado do personagem não permite montar a transferência.
    EstadoInvalido,
}

/// Oferta de um lado: slots da mochila (`0`–`63`) e moeda.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfertaDeTroca {
    /// Slots ofertados, sem repetição.
    pub slots: Vec<u8>,
    /// Moeda ofertada; reservada até o fim da sessão.
    pub moeda: i64,
}

impl OfertaDeTroca {
    /// Oferta vazia.
    #[must_use]
    pub fn vazia() -> Self {
        Self::default()
    }
}

/// Pedido pendente de abertura de troca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PedidoDeTroca {
    /// Sessão que pediu a troca.
    pub de: SessionId,
    /// Sessão que recebeu o pedido.
    pub para: SessionId,
    /// Instante de criação em milissegundos.
    pub criado_em_ms: u64,
}

/// Sessão de troca aberta entre dois personagens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessaoDeTroca {
    id: u64,
    participantes: [SessionId; 2],
    ofertas: [OfertaDeTroca; 2],
    versao: u64,
    confirmacoes: [Option<u64>; 2],
    expira_em_ms: u64,
}

impl SessaoDeTroca {
    /// Identificador da sessão de troca.
    #[must_use]
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Participantes na ordem fixa `[a, b]`.
    #[must_use]
    pub fn participantes(&self) -> [SessionId; 2] {
        self.participantes
    }

    /// Oferta de um participante (`0` ou `1`).
    #[must_use]
    pub fn oferta(&self, indice: usize) -> Option<&OfertaDeTroca> {
        self.ofertas.get(indice)
    }

    /// Versão atual das ofertas; qualquer alteração a incrementa.
    #[must_use]
    pub fn versao(&self) -> u64 {
        self.versao
    }

    /// `true` quando os dois lados confirmaram a versão atual.
    #[must_use]
    pub fn confirmada(&self) -> bool {
        self.confirmacoes[0].is_some()
            && self.confirmacoes[0] == self.confirmacoes[1]
            && self.confirmacoes[0] == Some(self.versao)
    }

    /// Índice do participante (`0` ou `1`).
    #[must_use]
    pub fn indice_de(&self, sessao: SessionId) -> Option<usize> {
        self.participantes
            .iter()
            .position(|participante| *participante == sessao)
    }

    /// Sessão do outro participante.
    #[must_use]
    pub fn outro(&self, sessao: SessionId) -> Option<SessionId> {
        let indice = self.indice_de(sessao)?;
        Some(self.participantes[1 - indice])
    }

    /// Instante de expiração em milissegundos.
    #[must_use]
    pub fn expira_em_ms(&self) -> u64 {
        self.expira_em_ms
    }
}

/// Resultado de confirmar uma oferta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmacao {
    /// Só este lado confirmou; falta o outro.
    Aguardando,
    /// Os dois lados confirmaram a mesma versão; a troca pode ser efetivada.
    Pronta,
}

mod registro;
pub use registro::Trocas;

mod oferta;
pub use oferta::{montar_troca, validar_oferta};
