//! Alvo `integracao` — pacote → fio → pacote, só pela API pública.
//!
//! O `roundtrip` compõe codec, ofuscação, checksum e os payloads portados; o suporte comum fica em
//! `tests/comum/`. O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "integracao/roundtrip.rs"]
mod roundtrip;
