//! Alvo `contrato` — o pacote de fio contra o golden e os limites do codec.
//!
//! `pacotes` congela cada pacote portado contra `tests/fixtures/cliente/*.json`; `limites` prova o que
//! bytes de rede podem fazer com o decodificador; `gerado` congela as tabelas isoladas. As guardas
//! de IO e de 300 linhas ficam no alvo `qualidade`. Nenhum deles abre socket: a entrada é arquivo
//! versionado, byte em memória ou leitura do próprio crate.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "contrato/gerado.rs"]
mod gerado;

#[path = "contrato/goldens.rs"]
mod goldens;

#[path = "contrato/limites.rs"]
mod limites;

#[path = "contrato/pacotes.rs"]
mod pacotes;
