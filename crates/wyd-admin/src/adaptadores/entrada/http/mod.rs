//! HTTP do processo — sondas, autenticação de serviço, despecho por rota, moderação, carteira,
//! configuração de canal, imposto, preço, custódia do mercado, leitura pública e banco.
//!
//! O caminho de produção (`servir_com_banco`) lê `WYD_DB_URL_ADMIN` pelo
//! composition root e atende `/health`, `/ready`, `GET /actions/{key}`,
//! `POST /accounts`, `POST /accounts/{id}/moderation`, `POST /accounts/{id}/wallet-adjustments`,
//! `PUT /channels/{group_id}/{channel}`, `PUT /cities/{code}/tax`,
//! `PUT /items/{item_index}/prices/{npc_id}`, `POST /characters/{id}/escrow`,
//! `POST /escrows/{id}/{deliver|return|cancel}`, as rotas públicas de leitura de `conteudo` e as
//! rotas de sessão do portal (`/portal-sessions` e `/portal-persons/{id}/sessions`, `G3`), usando
//! `crate::bootstrap::banco::Banco`.
//!
//! Este módulo guarda o transporte: leitura de requisição, autenticação, envelope de resposta e
//! log. O catálogo de rotas fica em [`rotas`], e cada assunto trata a própria rota em um submódulo.
//! Os avaliadores em memória continuam existindo para os testes de contrato.
// A sonda de saúde é do `wyd-net` (`probe`), o mesmo dono que o `wyd-server` usa
// (`ORG-03`); o `pub use` mantém `http::sondar` e `http::status_ok` no mesmo caminho.
pub use wyd_net::probe::{sondar, status_ok};

pub mod autenticacao;
pub mod despacho;
pub mod requisicao;
pub mod resposta;
pub mod saude;
pub mod servidor;

mod canal;
mod carteira;
mod consulta;
mod conta;
pub(crate) mod conteudo;
mod controle;
mod economia;
mod mercado;
mod moderacao;
mod pessoa;
mod portal;
pub mod rotas;
