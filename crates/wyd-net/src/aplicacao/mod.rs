//! Casos de uso do `wyd-net` (`N3`): aceitar conexão, manter sessão e drenar saída.
//!
//! A camada coordena domínio e portas; não abre listener, socket nem driver concreto.

pub mod aceitar_conexao;
pub mod drenar_saida;
pub mod manter_sessao;
