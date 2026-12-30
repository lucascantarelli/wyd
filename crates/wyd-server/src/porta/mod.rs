//! Contratos de saída do `wyd-server`.
//!
//! Cada porta diz o que a aplicação precisa de fora, sem expor driver SQL, socket ou segredo de
//! autenticação. Os adaptadores concretos (arquivo de contas, pool PostgreSQL e fila em memória)
//! são injetados pelo bootstrap ou pela borda.

pub mod bau;
pub mod checkpoint;
pub mod contas;
pub mod controle;
pub mod conversa;
pub mod metricas;
pub mod mundo;
pub mod npc;
pub mod party;
pub mod prontidao;
pub mod quest;
pub mod relogio;
pub mod repositorio_entrega;
pub mod repositorio_sessao;
pub mod troca;
