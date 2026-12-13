//! Regras puras do domínio: sem I/O, sem `async` e sem `sqlx`.
//!
//! Cada assunto tem o seu arquivo. `erro` guarda o traço que traduz a falha de
//! domínio em status e código `ADM_*`; `conteudo` é a leitura pública do
//! gateway (`G1`). O adaptador HTTP só valida a forma e chama estas regras.

pub mod canal;
pub mod carteira;
pub mod conta;
pub mod conteudo;
pub mod controle;
pub mod economia;
pub mod erro;
pub mod idempotencia;
pub mod mercado;
pub mod moderacao;
pub mod papel;
pub mod pessoa;
pub mod portal;
