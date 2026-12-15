//! Formato do `serverlist.bin` e do `sn.bin` — fachada do adaptador de formato.
//!
//! O codec binário mora em [`crate::adaptador::formato::serverlist`]; o modelo (`Entrada`,
//! `CanalJogo`, `SnInfo`, dimensões) em [`crate::modelo::canal`] e as regras puras em
//! [`crate::dominio::lista_servidores`]. Esta fachada mantém os caminhos públicos históricos.

pub use crate::adaptador::formato::serverlist::{
    build, build_sn, decode, parse_sn, ServerlistError, ADDR_LEN, BIN_SIZE, COUNTER_OFFSET,
    NAME_LEN, OBFUSCATION_KEY, SN_SIZE, SN_SLOTS,
};
pub use crate::dominio::lista_servidores::{
    canais_do_grid, channel_row_count, filled, validar_canal, ListaError,
};
pub use crate::modelo::canal::{CanalJogo, Entrada, SnInfo, CHANNEL_COUNT, GROUP_COUNT};
