//! Alvo `contrato` — skeleton do envelope de cada rota.
//!
//! Planejado em `planejamento-0.1.0/wyd-admin/docs/planos/plano-de-testes.md`: cada rota de ação
//! devolve o mesmo envelope (`ok`, `data`, `error`) e o status de contrato, sem banco. O primeiro
//! assunto entra em `tests/contrato/envelope.rs` e este arquivo passa a ser o agregador.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`. Alvo sem teste é
//! permitido enquanto a página do plano não fechar o primeiro cenário.

#![allow(dead_code)]
