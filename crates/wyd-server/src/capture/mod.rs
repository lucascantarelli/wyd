//! ECAP local e formato `capture.wydcap` (`endpoint-de-captura.md`).
//!
//! `ecap` escuta só em loopback, aceita uma conexão, retransmite ao peer e grava; `wydcap` é o
//! arquivo binário v1; `hash` traz CRC32 e SHA-256 sem dependência externa.

pub mod ecap;
pub mod hash;
pub mod wydcap;

pub use ecap::{
    agora_utc, capturar, dentro_de_repositorio, sha256_arquivo, validar_listen, validar_peer,
    Comando, Config, Erro, Estado, Evento,
};
pub use hash::{crc32, sha256_hex};
pub use wydcap::{verificar, Cabecalho, Gravador, Resumo};
