//! Política pura do transporte (`N2`): sessão, taxa e pressão.
//!
//! O domínio não conhece Tokio, socket, relógio do sistema nem adaptador. Sessão, balde
//! de fichas e fila de saída são tipos síncronos; o adaptador Tokio e a API assíncrona
//! ficam fora desta pasta.

pub mod pressao;
pub mod sessao;
pub mod taxa;
