//! Alvo `sistema` — o servidor contra PostgreSQL 17 real.
//!
//! Quatro assuntos: `delivery`, o dreno de `ops.delivery_queue`, `sessao`, a sessão/personagem
//! persistidos pelo adaptador de produção com a série aplicada, `pin`, o PIN/bloqueio/auditoria em
//! `game.account`/`ops.audit_log`, e `sessao_processo`, o processo real do `wyd-server` com cliente
//! CPSock via TCP contra PostgreSQL real. A feature `pg` mora no
//! assunto (`#![cfg(feature = "pg")]`), não em `required-features`: sem ela o alvo compila vazio
//! em vez de desaparecer. O módulo `npc_loja` cobre a leitura real de `content.npc_shop_item` e o
//! boot fail-closed quando esse conteúdo não carrega; `npc_bau` cobre a leitura real do baú da conta
//! (`merchant=2`) em `game.account_wallet`/`game.vault_item`.
//!
//! O Cargo descobre este arquivo, então o `Cargo.toml` não tem `[[test]]`. O módulo de apoio
//! `login_comum` é o mesmo cliente CPSock usado pelo alvo `e2e`.

#[path = "suporte/login_comum.rs"]
mod login_comum;

#[path = "sistema/delivery_pg.rs"]
mod delivery_pg;

#[path = "sistema/sessao_pg.rs"]
mod sessao_pg;

#[path = "sistema/pin_pg.rs"]
mod pin_pg;

#[path = "sistema/pin_processo_pg.rs"]
mod pin_processo_pg;

#[path = "sistema/sessao_processo_pg.rs"]
mod sessao_processo_pg;

#[path = "sistema/troca_canal_pg.rs"]
mod troca_canal_pg;

#[path = "sistema/npc_loja_pg.rs"]
mod npc_loja_pg;

#[path = "sistema/npc_bau_pg.rs"]
mod npc_bau_pg;

#[path = "sistema/bau_movimento_pg.rs"]
mod bau_movimento_pg;

#[path = "sistema/bau_propriedade_pg.rs"]
mod bau_propriedade_pg;

#[path = "sistema/quest_pg.rs"]
mod quest_pg;

#[path = "sistema/restart_pg.rs"]
mod restart_pg;

#[path = "sistema/gm_pg.rs"]
mod gm_pg;

#[path = "sistema/gm_extras_pg.rs"]
mod gm_extras_pg;

#[path = "sistema/level_item_pg.rs"]
mod level_item_pg;

#[path = "sistema/party_trade_pg.rs"]
mod party_trade_pg;

#[path = "sistema/arch_extra_pg.rs"]
mod arch_extra_pg;
#[path = "sistema/arch_pg.rs"]
mod arch_pg;

#[path = "sistema/arch_processo_pg.rs"]
mod arch_processo_pg;

#[path = "sistema/bonus_pg.rs"]
mod bonus_pg;

#[path = "sistema/bonus_nivel_pg.rs"]
mod bonus_nivel_pg;

#[path = "sistema/bonus_skill_pg.rs"]
mod bonus_skill_pg;

#[path = "sistema/skill_bonus_pg.rs"]
mod skill_bonus_pg;
