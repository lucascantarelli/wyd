//! Alvo `contrato` — o que o servidor promete sem abrir socket.
//!
//! `status` cobre o corpo do `serv00.htm` e a sonda UDP; `monitoramento` confere as métricas e os alvos
//! do Compose. Nenhum dos dois sobe processo ou porta.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "contrato/monitoramento.rs"]
mod monitoramento;

#[path = "contrato/status.rs"]
mod status;
