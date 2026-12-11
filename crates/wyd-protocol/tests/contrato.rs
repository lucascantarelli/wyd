//! Alvo `contrato` — o pacote de fio contra o golden e os limites do codec.
//!
//! `pacotes` congela cada pacote portado contra `tests/fixtures/cliente/*.json`; `limites` prova o que
//! bytes de rede podem fazer com o decodificador. Nenhum dos dois abre socket: a entrada é arquivo
//! versionado ou byte em memória.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "contrato/limites.rs"]
mod limites;

#[path = "contrato/pacotes.rs"]
mod pacotes;
