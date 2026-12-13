//! Alvo `runner` — a porta `AdaptadorPostgres`, o ledger e o advisory lock (`CAP-37`).
//!
//! Alvo único do estado "URL com papel `wyd_migrator`": o preflight do runner
//! recusa outro papel e o alvo fala por `WYD_DB_TEST_URL`, com TCP em loopback.

#[path = "runner/runner_pg.rs"]
mod runner_pg;
