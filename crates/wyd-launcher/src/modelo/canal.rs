//! Modelo da lista de servidores/canais do cliente 7662.
//!
//! Só os tipos e dimensões da grade. O encode/decode do `serverlist.bin` e do `sn.bin` continua
//! no adaptador de formato até a fase `L4`; as regras de canal vivem em
//! [`crate::dominio::lista_servidores`].

/// Quantidade de grupos (servidores) que o cliente lista.
pub const GROUP_COUNT: usize = 10;
/// Canais por grupo (10 + cabeçalho).
pub const CHANNEL_COUNT: usize = 11;

/// Uma entrada do registro `<grupo> <canal> <endereço>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    /// Grupo (0..GROUP_COUNT).
    pub grupo: usize,
    /// Canal (0..CHANNEL_COUNT).
    pub canal: usize,
    /// Endereço (host ou URL de status).
    pub endereco: String,
}

/// Canal de jogo conectável, lido da grade `[grupo][canal]`.
///
/// Só as células de canal (1..`CHANNEL_COUNT`) entram: a célula 0 de cada grupo é a URL de
/// status do `serv00.htm`, não um canal ao qual o launcher se conecte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanalJogo {
    /// Grupo (0..GROUP_COUNT).
    pub grupo: usize,
    /// Canal (1..CHANNEL_COUNT).
    pub canal: usize,
    /// Endereço do canal.
    pub endereco: String,
}

/// Resultado de `parse_sn`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnInfo {
    /// Primeiro byte do slot 0 (medido 0xd6).
    pub first_byte: u8,
    /// 11 nomes de slot.
    pub names: Vec<String>,
    /// 11 contadores int32 LE.
    pub counters: Vec<i32>,
}
