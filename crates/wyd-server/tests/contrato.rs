//! Alvo `contrato` — o que o servidor promete sem abrir socket.
//!
//! `status` cobre o corpo do `serv00.htm` e a sonda UDP; `monitoramento` confere as métricas e os alvos
//! do Compose; `adaptadores` guarda a árvore da R4 e a ligação do core. As guardas de camadas e o
//! teto de 300 linhas ficam no alvo `qualidade`. Nenhum deles sobe processo ou porta.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "contrato/adaptadores.rs"]
mod adaptadores;

#[path = "contrato/monitoramento.rs"]
mod monitoramento;

#[path = "contrato/status.rs"]
mod status;
