//! endpoint de controle. Reserva do plano (`planejamento-1.0.0/wyd-server/`);
//! sem comportamento (2026-11-26).
//!
//! **Lacuna em 2026-12-03:** este módulo ainda não tem handler nem rota. O
//! processo publica somente `GET /health`, `GET /ready` e `GET /serv00.htm`
//! (`crate::health`); um `POST /internal/v1/control` recebe `405` e o cliente do
//! `wyd-admin` o traduz em `503 ADM_SERVER_UNAVAILABLE`. O Compose de
//! desenvolvimento já aponta `WYD_SERVER_CONTROL_URLS` para os dois canais,
//! mas kick/broadcast reais não podem ser provados enquanto o endpoint não
//! existir.
