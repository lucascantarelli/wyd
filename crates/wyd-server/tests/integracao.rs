//! Alvo `integracao` — listeners locais e colaboração entre módulos.
//!
//! `controle_http` prova que o bind das sondas serve só HTTP e devolve `404` no caminho do
//! controle; o controle TLS tem alvo próprio (`controle_tls`). `http_status` liga a rota ao
//! módulo de status; `ecap` cobre a captura bidirecional; `peer_a1` liga o ECAP ao peer local.
//! Tudo em `127.0.0.1`, sem banco.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`.

#[path = "integracao/captura_restart.rs"]
mod captura_restart;

#[path = "integracao/controle_http.rs"]
mod controle_http;

#[path = "integracao/ecap.rs"]
mod ecap;

#[path = "integracao/http_status.rs"]
mod http_status;

#[path = "integracao/peer_a1.rs"]
mod peer_a1;
