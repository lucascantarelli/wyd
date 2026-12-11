//! Skeleton do assunto `papel` — `401`/`403` e `GRANT` real do papel `wyd_admin`.
//!
//! Planejado em `planejamento-0.1.0/wyd-admin/docs/planos/plano-de-testes.md` e em `LAC-ADM-01`:
//! o processo conecta com `wyd_admin`, confere `current_user` e o banco recusa o que o papel não tem.
//! O primeiro cenário entra aqui; até lá o assunto existe e não roda teste.
//!
//! A feature `pg` já vale para o alvo todo: sem ela este arquivo nem é compilado.

#![cfg(feature = "pg")]
