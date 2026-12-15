//! Erro de encode/decode do formato `serverlist.bin`/`sn.bin`.

/// Erro de encode/decode do formato.
#[derive(Debug, PartialEq, Eq)]
pub enum ServerlistError {
    /// Tamanho de entrada inválido.
    TamanhoInvalido {
        /// Tamanho exigido pelo formato.
        esperado: usize,
        /// Tamanho recebido.
        obtido: usize,
    },
    /// Endereço não cabe na célula.
    EnderecoLongo {
        /// Grupo do canal com endereço longo.
        grupo: usize,
        /// Canal com endereço longo.
        canal: usize,
    },
    /// Grupo fora de `0..GROUP_COUNT`.
    GrupoForaDoIntervalo {
        /// Grupo pedido.
        grupo: usize,
    },
    /// Canal fora de `0..CHANNEL_COUNT`.
    CanalForaDoIntervalo {
        /// Canal pedido.
        canal: usize,
    },
    /// Slot fora do intervalo.
    SlotInvalido(usize),
    /// Nome de servidor não cabe no slot.
    NomeLongo {
        /// Slot com nome longo.
        slot: usize,
    },
    /// Identidade sem servidor para o slot.
    SemServidor(usize),
}

impl std::fmt::Display for ServerlistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TamanhoInvalido { esperado, obtido } => {
                write!(f, "tamanho {obtido}, esperado {esperado}")
            }
            Self::EnderecoLongo { grupo, canal } => {
                write!(f, "endereço longo em grupo {grupo} canal {canal}")
            }
            Self::GrupoForaDoIntervalo { grupo } => write!(f, "grupo {grupo} fora do intervalo"),
            Self::CanalForaDoIntervalo { canal } => write!(f, "canal {canal} fora do intervalo"),
            Self::SlotInvalido(s) => write!(f, "slot inválido: {s}"),
            Self::NomeLongo { slot } => write!(f, "nome longo no slot {slot}"),
            Self::SemServidor(s) => write!(f, "identidade sem servidor.{s}"),
        }
    }
}

impl std::error::Error for ServerlistError {}
