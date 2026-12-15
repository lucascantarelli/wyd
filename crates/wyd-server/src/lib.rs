//! `wyd-server` — composição de canal, health, controle, captura (ECAP) e peer de A1.
//!
//! A árvore segue o plano de camadas aceito: `dominio` puro, `aplicacao` e `porta` sem borda,
//! `adaptador` de entrada/saída, `infra` concreta e `bootstrap` de configuração/composição.
//! O binário principal sobe as sondas de processo e o login CPSock da etapa 0 do `EPROD`
//! (`_MSG_AccountLogin` → recusa `0x011C` ou `_MSG_CNFAccountLogin`); mundo, personagem e
//! sessão continuam fora. O `ECAP` (`wyd-capture-endpoint`) e o peer local de captura
//! (`wyd-peer-a1`, opção A de §9) existem como harness de captura, não como servidor de jogo.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod adaptador;
pub mod aplicacao;
pub mod bootstrap;
pub mod dominio;
pub mod infra;
pub mod lifecycle;
pub mod porta;
pub mod status;
