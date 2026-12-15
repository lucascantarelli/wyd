//! Alvo `contrato` — o que o servidor promete sem abrir socket.
//!
//! `status` cobre o corpo do `serv00.htm` e a sonda UDP; `monitoramento` confere as métricas e os alvos
//! do Compose; `dominio` guarda a fronteira pura de `src/dominio/` (sem ambiente, socket, banco ou
//! runtime); `adaptadores` guarda a árvore da R4, a ligação do core e o teto de 300 linhas; `importacao`
//! guarda o grafo de imports entre as camadas. Nenhum deles sobe processo ou porta.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "contrato/adaptadores.rs"]
mod adaptadores;

#[path = "contrato/dominio.rs"]
mod dominio;

#[path = "contrato/importacao.rs"]
mod importacao;

#[path = "contrato/monitoramento.rs"]
mod monitoramento;

#[path = "contrato/status.rs"]
mod status;
