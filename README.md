<div align="center">

# ⚔️ WYD 0.1.0

**A reimplementação do MMORPG WYD2 em Rust, PostgreSQL e Next.js — planejada sistema por sistema e executada por fatias verificáveis.**

> **Marco atual:** `0.1.0` (stage 0). **Alvo:** `1.0.0` (loop jogável).

<img src="https://img.shields.io/badge/status-em%20execu%C3%A7%C3%A3o-2563eb" alt="Em execução">
<img src="https://img.shields.io/badge/vers%C3%A3o-0.1.0-7c3aed" alt="Versão 0.1.0">
<img src="https://img.shields.io/badge/Rust-stable-000?logo=rust&logoColor=white" alt="Rust">
<img src="https://img.shields.io/badge/PostgreSQL-17-4169E1?logo=postgresql&logoColor=white" alt="PostgreSQL 17">
<img src="https://img.shields.io/badge/Zensical-0.1-8d6e63" alt="Zensical 0.1">
<img src="https://img.shields.io/badge/licen%C3%A7a-GPL--2.0-blue" alt="GPL-2.0">

[🌐 Site publicado (GitHub Pages)](https://lucascantarelli.github.io/wyd/) · [🧭 Panorama](planejamento-0.1.0/wyd-0.1.0.md) · [🤖 Regras para agentes](AGENTS.md) · [🗄️ Piloto `wyd-db`](planejamento-0.1.0/wyd-db/wyd-db-0.1.0.md)

</div>

---

## O que é este repositório

O marco atual é a **`0.1.0`** (stage 0); o alvo é a **`1.0.0`**: um servidor de WYD2 com o protocolo CPSock do cliente original, motor em
Rust, persistência em PostgreSQL 17, portal em Next.js, launcher Tauri e documentação publicada.

O repositório está em **execução por fatias**: o planejamento de cada sistema é a fonte de decisão e o
código nasce sob páginas `aceitas`. A fase 1 do `wyd-admin` foi entregue (`ADM-01`–`ADM-10`, issues
#208–#217), com 11 rotas de ação, testes de lib, cenários PostgreSQL e cobertura de linha de
87,78% (`V`, 2026-12-01). O portal entregou as 12 fatias `WYDPOR-F0`–`F11` (F0 `#160`; F1–F11 `#161`–`#171`; PR #336) e os
crates de jogo avançaram em fatias verificáveis: `wyd-net` F1–F4, `wyd-core` F1–F4, `wyd-server` F1–F3,
`wyd-sim` F1–F3 e `wyd-bots` F1–F3 (PR #335). O `wyd-protocol` recebeu o lote de hardening #342–#356
(PR #358): `FrameBuffer`, enquadramento exato, checksum observável, `decode_checked` e classificação de
erro, com **testes verdes** (`V`, 2026-12-04). O `wyd-client` fechou F1 e F2 no #361: o patch da
`0.1.0` passou a ser aplicado sobre uma cópia da árvore 7662 e conferido byte a byte, e a CLI de captura
saiu de 72,21% para **86,41%** de linha, acima do piso de 85% do sistema — o #341 trouxe a crate para o
`make` e para o CI. O que continua bloqueado é o **handshake real do fio**:
`LPRT-03`/`LPRT-06` exigem captura e segunda leitura do cliente 7662 (`V`, 2026-12-04). O workspace Cargo
único entrou na raiz em 2026-12-04 (`ADR-OPS-0001`); runner de migrations como serviço e ambiente de
produção continuam fora. O `deprecated/` é referência legada, nunca fonte.

| Existe | Não existe ainda |
|---|---|
| `planejamento-0.1.0/` com o panorama e os 13 sistemas | produção, runner de migrations como serviço e release assinada do launcher |
| site Zensical montado em `wyd-docs/` | runner de migrations como serviço e deploy de produção |
| workspace Cargo único na raiz (`ADR-OPS-0001`) com **11 pacotes** e um `Cargo.lock`: `wyd-db`, `wyd-launcher` (manifesto, verificação, patch, `serverlist.bin`/`sn.bin`, `Config.bin` e abertura do `WYD.exe`), `wyd-launcher-ui` (janela Tauri com página estática, menu de configuração e botão Jogar), `wyd-admin`, `wyd-server` (sondas HTTP, `/serv00.htm`, sonda UDP, controle `POST /internal/v1/control`, `wyd-capture-endpoint` e `wyd-peer-a1`), `wyd-net` (transporte, sessão única, limites, backpressure e métricas), `wyd-core` (tick/ECS, combate, classes, IA, skills e quests), `wyd-sim` (fórmulas puras de dano, acerto, drop, economia e progressão) e `wyd-bots` (QA de processo, carga e convivência); `wyd-client/tools` com a CLI `wyd-captura` (testes e 86,41% de linha, no `make` e no CI desde o #341); `wyd-protocol` com codec, 198 opcodes, 23 layouts tipados, 3 alvos e testes, mas nenhum handshake provado por captura | handshake de fio provado (`LPRT-03`/`LPRT-06`), EPROD e produção |
| `crates/wyd-admin` com 33 `.rs`, testes de lib e 6 alvos PostgreSQL; 11 rotas de ação e 3 utilitárias | tela de administração — o admin é API interna, por contrato |
| série de **36** `.sql` em `crates/wyd-db/migrations/`, aplicada do zero num PG17 pelo runner (ledger em 36); `0029` cria as views de presença, armaria, equipamento, skills e ficha de item; os seis seeds `0016`–`0027` estão aplicados e selam `content_version = 7` (contagem no panorama §1) | captura real do cliente 7662, segunda leitura e golden de fio |
| `wyd-portal/` Next.js com as fatias F1–F11: 19 páginas (`/`, conta, notícias, rankings, WYDpedia, atlas, busca, download, personagem, mercado, admin) e 22 rotas de API; domínio em `src/bff/dominio/`, sessão/argon2/TOTP em `src/auth/` e cliente HTTP do `wyd-admin` em `src/admin/client.ts` | BFF do portal consumindo o `wyd-admin` real em produção (o E2E usa servidor HTTP falso) |
| `wyd-protocol` com codec, opcodes e payloads gerados | handshake provado por captura (goldens de fio) |
| `.github/workflows/ci.yml` roda num run por evento os gates de código, banco, documentação e segurança, a matriz PostgreSQL dos crates, a cobertura do admin, o job `portal / F1–F11` (npm ci, typecheck, build, migrations e E2E em PostgreSQL 17) e a imagem do site — jobs, matrizes e piso de cobertura têm dono em `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`; `pages.yml` publica o site em `develop`; `code-stable.yml` é o sinal diário e `images.yml` a sentinela semanal do digest das imagens base | empacotamento NSIS do launcher |

Números medidos em **2026-12-04** vivem em [`planejamento-0.1.0/status-planejamento.md`](planejamento-0.1.0/status-planejamento.md)
e em [`planejamento-0.1.0/wyd-0.1.0.md`](planejamento-0.1.0/wyd-0.1.0.md) §1, com comando e data. Este README não replica
contagem: aponta o dono.

O site oficial de documentação está publicado em [GitHub Pages](https://lucascantarelli.github.io/wyd/).
Em **2026-11-19**, o PR #44 corrigiu o carregamento do bundle browser do Highlight.js 11.12.0; o deploy automático terminou com sucesso e a verificação no site público encontrou o bundle HTTP 200, sem `require is not defined` nem o erro em `highlightElement`. Isso valida o site de documentação, não significa que o jogo esteja implementado.

## Por onde começar

| Se você é… | Leia |
|---|---|
| **novo no projeto** | [`planejamento-0.1.0/wyd-0.1.0.md`](planejamento-0.1.0/wyd-0.1.0.md) — estado medido, divergências e fases |
| **agente de IA ou contribuidor** | [`AGENTS.md`](AGENTS.md) — hierarquia de fontes, invariantes e fluxo |
| **vai trabalhar no banco** | [`wyd-db-0.1.0.md`](planejamento-0.1.0/wyd-db/wyd-db-0.1.0.md), [`lacunas.md`](planejamento-0.1.0/wyd-db/lacunas.md) e [`convencoes.md`](wyd-docs/docs/sistemas/wyd-db/convencoes.md) |
| **vai trabalhar no fio** | [`wyd-protocol-0.1.0.md`](planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md) e [`lacunas.md`](planejamento-0.1.0/wyd-protocol/lacunas.md) |
| **vai mexer no site** | [`guia de contribuição`](wyd-docs/docs/contribuir/index.md) e [`planejamento do projeto`](planejamento-0.1.0/wyd-ops/docs/planos/planejamento-do-projeto.md) |
| **vai trabalhar no admin ou no portal** | [`wyd-admin-0.1.0.md`](planejamento-0.1.0/wyd-admin/wyd-admin-0.1.0.md) e [`wyd-portal-0.1.0.md`](planejamento-0.1.0/wyd-portal/wyd-portal-0.1.0.md) |

## Estrutura

```text
planejamento-0.1.0/      # fonte de verdade nível 1: 13 sistemas, um por pasta
├── wyd-0.1.0.md         # panorama medido: estado, fases, mapa (§7) e layout (§8)
└── <sistema>/           # por sistema: dashboard, lacunas.md e docs/
wyd-docs/                # site Zensical (config, páginas, montagem e gate)
wyd-portal/              # Next.js: app em src/app, módulos do plano, tests/ e public/
wyd-client/              # cliente real: files/ ignorado; tools/ com a CLI wyd-captura (LCLI-04)
wyd-ops/                 # 4 Dockerfiles, scripts/ (ci/) e deny.toml
crates/wyd-db/           # crate com comportamento: Cargo.toml, src/, tests/ e 35 .sql
crates/wyd-admin/        # API interna: 11 rotas de ação, banco, idempotência, log e testes PG
crates/                  # 10 pacotes do workspace único; a janela Tauri é wyd-launcher-ui
.vscode/                 # settings, launch, tasks e extensions para a IDE
docker-compose.yml       # todos os serviços; valores do .env; sem build:
docker-compose.override.yml  # automático: build, tag :dev e restart de dev
docker-compose.monitoring.yml  # opt-in (-f): Prometheus, Loki, Alloy e Grafana
.github/                 # workflows e actions compostas (dono: wyd-ops)
deprecated/              # referência legada, ignorada pelo git: nunca é fonte
```

Dono de cada artefato, pasta reservada, regra por tipo e as exceções de raiz estão na página
autoritativa [`estrutura-de-pastas-e-modulos.md`](wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md)
§2 e §2.4; a verificação é `make layout`. A árvore acima é só o mapa visual da raiz.

## Variáveis de ambiente

O modelo versionado é o [`.env.example`](.env.example) da raiz; o `.env` real (ignorado pelo git)
sai dele com `cp .env.example .env`. Nenhum binário Rust carrega `.env`: fora do container as
variáveis vêm do shell, dentro dele do Compose/Dockerfile. O Next.js só lê `.env*` dentro de
`wyd-portal/`, então `make env` gera `wyd-portal/.env.local` a partir do `.env` da raiz — a fonte
continua sendo uma só. O alvo não sobrescreve o que existe: se o `.env.local` já estiver lá ele
recusa e não escreve nada; `make env FORCE=1` copia o atual para
`wyd-portal/.env.local.bak-<data>` antes de gravar o novo.

| Grupo | Variável | Quem lê | Padrão / modelo | Quando é obrigatória |
|---|---|---|---|---|
| Portal (Next.js) | `DATABASE_URL` | `wyd-portal/src/bff/env.ts` | — | DSN do portal no papel `wyd_portal`; o `make db-up` cria o papel e a série. |
| Portal (Next.js) | `SESSION_SECRET` | `wyd-portal/src/bff/env.ts` | — | Chave HS256 do cookie: no mínimo 32 caracteres, exclusiva de cada ambiente. |
| Portal (Next.js) | `TERMS_VERSION` | `wyd-portal/src/bff/env.ts` | `2026-12-03` | Versão de consentimento gravada em `portal.person_consent`. |
| Portal (Next.js) | `MFA_KEY` | `wyd-portal/src/auth/totp.ts` | — | AES-256-GCM em hex (64 caracteres) que sela o segredo TOTP; sem ela o segundo fator responde 503. |
| Portal (Next.js) | `MARKET_JOB_TOKEN` | `wyd-portal/src/app/api/mercado/fechar/route.ts` | — | Bearer do agendador que fecha anúncios expirados; a rota não é de jogador. |
| Portal (Next.js) | `WYD_ADMIN_URL` | `wyd-portal/src/admin/client.ts` | `http://127.0.0.1:7600` | Base HTTP do `wyd-admin` (contrato C4). Sem ela, custódia responde 503. |
| Portal (Next.js) | `WYD_ADMIN_TOKEN` | `wyd-portal/src/admin/client.ts` | — | Token de serviço que o portal apresenta ao `wyd-admin`; em produção use `WYD_ADMIN_SERVICE_TOKEN`. |
| Portal (Next.js) | `WYD_OPS_METRICS_URL` | `wyd-portal/src/bff/dominio/admin.ts` | — | Fonte das métricas de `/admin/monitoramento`; vazia, a tela mostra `não medido`. |
| Gateway (`wyd-admin`) | `WYD_GATEWAY_BIND` | `crates/wyd-admin/src/main.rs` | `127.0.0.1:7600` | Bind das sondas e das rotas do contrato; o container fixa `0.0.0.0:7600`. |
| Gateway (`wyd-admin`) | `WYD_DB_URL_ADMIN` | `crates/wyd-admin/src/main.rs` | — | Obrigatória: sem ela o processo recusa subir (`event=fatal motivo=dsn_ausente`). |
| Gateway (`wyd-admin`) | `WYD_ADMIN_SERVICE_TOKEN` | `crates/wyd-admin/src/http/mod.rs` | — | Token de serviço com papel `admin` (rotação: `_NEXT` vale ao mesmo tempo). |
| Gateway (`wyd-admin`) | `WYD_ADMIN_SERVICE_TOKEN_NEXT` | `crates/wyd-admin/src/http/mod.rs` | — | Segundo token de `admin` durante a rotação; vazio, só o atual vale. |
| Gateway (`wyd-admin`) | `WYD_ADMIN_SERVICE_TOKEN_MODERATOR` | `crates/wyd-admin/src/http/mod.rs` | — | Token com papel `moderator`: moderação, kick e broadcast. |
| Gateway (`wyd-admin`) | `WYD_ADMIN_SERVICE_TOKEN_MEMBER` | `crates/wyd-admin/src/http/mod.rs` | — | Token com papel `member`, existe para provar o 403 nas rotas de staff. |
| Gateway (`wyd-admin`) | `WYD_SERVER_CONTROL_URLS` | `crates/wyd-admin/src/server/mod.rs` | — | Mapa `grupo:canal=URL` do controle do `wyd-server`; malformado é fatal. |
| Gateway (`wyd-admin`) | `WYD_SERVER_CONTROL_TOKEN` | `crates/wyd-admin/src/server/mod.rs` | — | Bearer do endpoint interno de kick/broadcast; o mesmo valor no `wyd-server`. |
| Servidor (`wyd-server`) | `WYD_SERVER_GROUP_ID` | `crates/wyd-server/src/channel/mod.rs` | `1` | Grupo do canal desta instância (identidade no `game.server_channel`). |
| Servidor (`wyd-server`) | `WYD_SERVER_CHANNEL` | `crates/wyd-server/src/channel/mod.rs` | `1` | Número do canal; define IP e portas padrão quando os binds não vêm. |
| Servidor (`wyd-server`) | `WYD_SERVER_HEALTH_BIND` | `crates/wyd-server/src/bootstrap/sondas.rs` | `127.0.0.1:7101` | `/health`, `/ready` e `/serv00.htm`; vazio usa o bind padrão do canal. |
| Servidor (`wyd-server`) | `WYD_SERVER_METRICS_BIND` | `crates/wyd-server/src/bootstrap/sondas.rs` | `127.0.0.1:9898` | `/metrics` do Prometheus. |
| Servidor (`wyd-server`) | `WYD_SERVER_GAME_BIND` | `crates/wyd-server/src/bootstrap/sondas.rs` | `127.0.0.1:7200` | Listener TCP de jogo (o cliente 7662 ainda usa a porta fixa dele). |
| Servidor (`wyd-server`) | `WYD_SERVER_CPSOCK_BIND` | `crates/wyd-server/src/bootstrap/sondas.rs` | `127.0.0.1:8281` | Bind do login CPSock. |
| Servidor (`wyd-server`) | `WYD_SERVER_ACCOUNTS` | `crates/wyd-server/src/bootstrap/sondas.rs` | `crates/wyd-server/contas.dev` | Arquivo `login:hash-argon2id` do login; o hash se gera com `--hash-senha`. |
| Servidor (`wyd-server`) | `WYD_SERVER_FEATURES` | `crates/wyd-server/src/feature_flags.rs` | — | Lista separada por vírgula; prefixo `-` desliga (`-login,-metrics`). Vazio liga o padrão. |
| Servidor (`wyd-server`) | `WYD_DB_URL_GAME` | `crates/wyd-server/src/delivery/mod.rs` | — | DSN do papel de jogo para drenar `ops.delivery_queue`; vazio, o worker não sobe. |
| Servidor (`wyd-server`) | `WYD_SERVER_DELIVERY_INTERVAL_MS` | `crates/wyd-server/src/delivery/mod.rs` | `1000` | Intervalo do dreno da fila de entrega, em milissegundos. |
| Servidor (`wyd-server`) | `WYD_SERVER_DELIVERY_BATCH` | `crates/wyd-server/src/delivery/mod.rs` | `64` | Itens por ciclo do dreno. |
| Servidor (`wyd-server`) | `WYD_CAPTURE_SEM_CLIENTE_SECS` | `crates/wyd-server/src/capture/ecap/mod.rs` | `30` | Prazo do ECAP até o primeiro cliente. |
| Servidor (`wyd-server`) | `WYD_CAPTURE_OCIOSO_SECS` | `crates/wyd-server/src/capture/ecap/mod.rs` | `20` | Prazo sem tráfego antes de o ECAP encerrar a sessão. |
| Servidor (`wyd-server`) | `WYD_CAPTURE_MAX_SESSAO_SECS` | `crates/wyd-server/src/capture/ecap/mod.rs` | `120` | Teto de duração de uma sessão de captura. |
| Banco e migrations | `WYD_DB_URL` | `wyd-ops/scripts/db-init.sh` | — | DSN do bootstrap do desenvolvimento: provisionamento, senha `test` dos papéis de runtime (`wyd_portal` incluso), série e seed DEV-ONLY. |
| Banco e migrations | `WYD_PROVISION_DSN` | `crates/wyd-db/src/bin/wyd-db.rs` | — | Exigida por `wyd-db provision plan|apply|check`. |
| Banco e migrations | `WYD_MIGRATE_DSN` | `crates/wyd-db/src/bin/wyd-db.rs` | — | Exigida por `wyd-db migrate up|down`; o `db-init` do Compose aponta para `wyd_migrator`, para os `ALTER DEFAULT PRIVILEGES` de `0001` valerem. |
| Banco e migrations | `WYD_MIGRATIONS_DIR` | `crates/wyd-db/src/bin/wyd-db.rs` | `crates/wyd-db/migrations` | Pasta da série `.sql` aplicada pelo runner. |
| Banco e migrations | `WYD_MIGRATE_ALLOW_SUPERUSER` | `crates/wyd-db/src/bin/wyd-db.rs` | `0` | `1` autoriza migrations por superusuário. O `db-init` do Compose não precisa: aplica a série como `wyd_migrator`; o CI também não. |
| Banco e migrations | `WYD_DB_BOOT_DSN` | `crates/wyd-db/src/bin/wyd-db-boot.rs` | — | DSN do boot do banco (`wyd-db-boot`). |
| Banco e migrations | `WYD_DB_BOOT_FASES` | `crates/wyd-db/src/bin/wyd-db-boot.rs` | `0` | `1` liga o modo de fases do boot. |
| Testes PostgreSQL | `WYD_DB_TEST_URL` | `crates/wyd-db/tests/comum/mod.rs` | — | DSN do `db-test` lido pelo `psql` do host (modo CI). |
| Testes PostgreSQL | `WYD_DB_TEST_DSN` | `crates/wyd-db/tests/comum/pg.rs` | — | Nome próprio do caminho `sqlx`; `WYD_DB_TEST_URL` continua aceito. |
| Testes PostgreSQL | `WYD_DB_TEST_CONTAINER` | `crates/wyd-db/tests/comum/mod.rs` | — | Container do `db-test` para o `psql` via `docker exec` (modo local). |
| Testes PostgreSQL | `WYD_DB_TEST_USER` | `crates/wyd-db/tests/comum/mod.rs` | `postgres` | Usuário do `psql` quando o DSN não o traz. |
| Testes PostgreSQL | `WYD_DB_TEST_DB` | `crates/wyd-db/tests/comum/mod.rs` | `wyd` | Banco do `psql` quando o DSN não o traz. |
| Testes PostgreSQL | `WYD_DB_TEST_PORT` | `docker-compose.override.yml` | `55432` | Porta publicada em loopback pelo serviço `db-test` (tmpfs). |
| Testes PostgreSQL | `WYD_ADMIN_TEST_URL` | `crates/wyd-admin/tests/sistema/conta.rs` | — | DSN superusuário para os alvos PG do `wyd-admin`. |
| Testes PostgreSQL | `WYD_SERVER_TEST_URL` | `crates/wyd-server/tests/sistema/delivery_pg.rs` | — | DSN superusuário do alvo `delivery_pg` do `wyd-server`. |
| Testes PostgreSQL | `WYD_TEST_ADMIN_URL` | `wyd-portal/tests/e2e/fronteira-papel.mjs` | — | DSN superusuário do E2E de fronteira; presente, o E2E usa o banco do job. |
| Testes PostgreSQL | `WYD_ADMIN_BIN` | `wyd-portal/tests/e2e/fronteira-papel.mjs` | — | Binário do `wyd-admin` no E2E de fronteira; vazio usa `target/debug/wyd-admin`. |
| Testes PostgreSQL | `WYD_RUNNER_PG_FILHO` | `crates/wyd-db/tests/runner/runner_pg.rs` | — | Marca o processo filho do caso de runner; não definir à mão. |
| Testes PostgreSQL | `WYD_E2E_CPSOCK_BIND` | `crates/wyd-server/tests/e2e/login_do_binario.rs` | `127.0.0.1:8281` | Porta do binário do `wyd-server` no E2E de login. |
| Testes PostgreSQL | `WYD_E2E_ANEXAR` | `crates/wyd-server/tests/e2e/login_do_binario.rs` | — | Anexa o E2E de login a um processo já aberto em vez de subir outro. |
| Compose e imagens | `COMPOSE_PROJECT_NAME` | `docker-compose.yml` | `wyd` | Prefixo dos containers; o `db-test` vira `wyd-db-test-1`. |
| Compose e imagens | `WYD_DOCS_TAG` | `docker-compose.yml` | `latest` | Tag da imagem do site no GHCR: `latest`, `develop` ou o SHA do commit. |
| Compose e imagens | `WYD_DOCS_PORT` | `docker-compose.yml` | `8000` | Porta do site em loopback; o container escuta 8000. |
| Compose e imagens | `POSTGRES_USER` | `docker-compose.yml` | `wyd_admin` | Dono do PostgreSQL de desenvolvimento; entra no DSN do `gateway` e do `db-init`. |
| Compose e imagens | `POSTGRES_PASSWORD` | `docker-compose.yml` | — | Senha do PostgreSQL de dev e dos papéis criados pelo `db-init`. Entra sem valor no modelo: defina no `.env`; `test` é o valor das receitas de dev. |
| Compose e imagens | `POSTGRES_DB` | `docker-compose.yml` | `wyd` | Banco do PostgreSQL de dev; entra no DSN do `gateway` e do `db-init`. |
| Compose e imagens | `WYD_DB_PORT` | `docker-compose.yml` | `5432` | Porta do `db` em loopback. |
| Compose e imagens | `WYD_GATEWAY_PORT` | `docker-compose.yml` | `7600` | Porta do `gateway` no host (perfil `stack`). |
| Compose e imagens | `WYD_PORTAL_PORT` | `docker-compose.yml` | `3000` | Porta do portal no host (perfil `stack`). |
| Compose e imagens | `WYD_SERVER_CANAL1_PORT` | `docker-compose.yml` | `7101` | Porta de sondas do canal 1 em `127.0.0.2`. |
| Compose e imagens | `WYD_SERVER_STATUS_PORT` | `docker-compose.yml` | `7101` | Porta do status do grupo em `127.0.0.1` (`/serv00.htm`). |
| Compose e imagens | `WYD_SERVER_METRICS_CANAL1_PORT` | `docker-compose.yml` | `9898` | Porta de `/metrics` do canal 1. |
| Compose e imagens | `WYD_SERVER_CANAL2_PORT` | `docker-compose.yml` | `7102` | Porta de sondas do canal 2 em `127.0.0.3`. |
| Compose e imagens | `WYD_SERVER_METRICS_CANAL2_PORT` | `docker-compose.yml` | `9899` | Porta de `/metrics` do canal 2. |
| Compose e imagens | `WYD_PROMETHEUS_PORT` | `docker-compose.monitoring.yml` | `9090` | Prometheus em loopback (perfil `monitoring`). |
| Compose e imagens | `WYD_LOKI_PORT` | `docker-compose.monitoring.yml` | `3100` | Loki em loopback. |
| Compose e imagens | `WYD_GRAFANA_PORT` | `docker-compose.monitoring.yml` | `3001` | Grafana em loopback, anônimo `Viewer` e formulário desabilitado. |
| Launcher, bots e captura | `WYD_LAUNCHER_DIR` | `crates/wyd-launcher-ui/src/main.rs` | — | Pasta do cliente; vazia usa a do executável (`--dir` ganha da variável). |
| Launcher, bots e captura | `WYD_LAUNCHER_EXE` | `crates/wyd-launcher-ui/src/main.rs` | `WYD.exe` | Executável aberto pelo botão Jogar (`--exe` ganha da variável). |
| Launcher, bots e captura | `WYD_BOTS_ALVO` | `crates/wyd-bots/src/main.rs` | `127.0.0.1:7100` | Endereço que os bots de QA atacam (sonda de saúde por padrão). |
| Launcher, bots e captura | `WYD_BOTS_CONEXOES` | `crates/wyd-bots/src/main.rs` | — | Conexões do perfil de carga; vazio usa o perfil de referência. |
| Launcher, bots e captura | `WYD_BOTS_P95_MS` | `crates/wyd-bots/src/main.rs` | — | Teto de p95 aceito no perfil de carga; ultrapassar reprova o relatório. |
| Launcher, bots e captura | `WYD_ECAP_BIN` | `wyd-client/tools/src/main.rs` | — | Binário do ECAP que a CLI `wyd-captura` executa (`--ecap` ganha da variável). |
| Launcher, bots e captura | `WYD_PEER_BIN` | `wyd-client/tools/src/peer_process.rs` | — | Binário do `wyd-peer-a1`; vazio usa o irmão do `--ecap` (`--peer-bin` ganha da variável). |
| Só no CI | `SLACK_CI_WEBHOOK` | ``.github/workflows/ci.yml` (secret `SLACK_CI_WEBHOOK`)` | — | Webhook do relatório do run; sem ele o job de notificação só registra. |
| Só no CI | `PROJECT_TOKEN` | ``.github/workflows/issue-status.yml` (secret `PROJECT_TOKEN`)` | — | PAT que sincroniza o Project V2 com o estado das issues; sem ele o job só espelha em log. |
| Só no CI | `WYD_LAUNCHER_SIGNING_KEY` | ``.github/workflows/release.yml` (secret)` | — | Chave de assinatura do manifesto do launcher; nunca no repositório. |
| Só no CI | `WYD_MANIFEST_PUBLIC_KEY` | ``.github/workflows/ci.yml` (secret)` | — | Chave pública com que o CI e o `revalidar-manifesto.sh` conferem a assinatura. |
| Só no CI | `WYD_MANIFEST_SIGN` | `wyd-ops/scripts/ci/revalidar-manifesto.sh` | — | Caminho do binário `wyd-manifest-sign`; vazio, o script compila da árvore. |

Segredo (DSN com senha, `SESSION_SECRET`, `MFA_KEY`, token de serviço, chave de assinatura) fica no
`.env` local ou em secret do GitHub; o inventário e o gatilho de rotação têm dono no
ADR-OPS-0011. `make gate-fast` reprova variável lida pelo código que não esteja neste README e no
`.env.example`.

## Documentação

O site é gerado de `wyd-docs/docs/` pelo **Zensical**, configurado por `wyd-docs/zensical.toml`
(tema, cores, Markdown permitido, busca e `strict: true`). O build estrito reprova link quebrado e
âncora inexistente; a montagem e o gate rodam no CLI `wyd-ops`
(`uv run --project wyd-ops wyd-ops`), com os subcomandos `gate` e `docs`, resumo curto e `--json`
(contrato no ADR-OPS-0010).

Nada é montado à mão: a imagem é construída e publicada pelo CI
(`.github/workflows/ci.yml`, job `imagem-docs`) e o `docker compose` a consome.

```bash
docker compose pull docs                     # baixa a imagem publicada
docker compose up -d --no-build docs         # serve a imagem em http://127.0.0.1:8000
docker compose --profile gate run --rm gate  # monta, builda e roda a cadeia de verificação
make gate-fast                               # ciclo curto nativo (sem Docker nem build do site)
uv run --project wyd-ops wyd-ops docs build  # build do site no host (Zensical)
```

Hooks locais (uma vez por clone): `pip install pre-commit && pre-commit install`. Eles cobrem
higiene de texto, `cargo fmt` dos crates alterados e `make gate-fast` no `pre-push`; clippy e testes
continuam em `make lint`/`make test` e no CI. Config em `.pre-commit-config.yaml`.

Para construir da árvore de trabalho, sem tocar na imagem publicada:

```bash
docker compose up -d docs --build
make rollback TAG=<sha>   # puxa a tag publicada e sobe com --no-build
```

> O build do site roda também no Windows: o Zensical não tem a limitação de `PosixPath` do MkDocs 2.0.
> Os três passos equivalentes no host e a evidência de verificação estão em
> `planejamento-0.1.0/wyd-ops/plano-imagem-e-compose-do-site.md` §5.

## Como o trabalho anda

1. **Medir** o que existe antes de afirmar qualquer coisa.
2. **Planejar** no sistema dono, com requisito, evidência (`V`/`H`/`P`) e lacuna com dono.
3. **Validar** pelo gate do sistema: cabeçalho, link que resolve, sem placeholder, sem segredo,
   revisão de quem não escreveu.
4. **Implementar** só depois do gate de planejamento: uma issue por PR, teste antes, cobertura mínima
   definida em [`AGENTS.md`](AGENTS.md) §8, documentação atualizada na mesma entrega.

Mudança de arquitetura, escopo ou nomenclatura é **proposta**, não commit: o time aprova, a decisão
vira ADR com "como verificar" e a lacuna fecha com data.

## Próximos passos

O que resta não é criar estrutura: é **destravar prova externa e decisão de dono**. O estado medido e a
ordem das dependências estão em [`planejamento-0.1.0/wyd-0.1.0.md` §4 e §7](planejamento-0.1.0/wyd-0.1.0.md#4-plano-de-fases).

1. **Captura e segunda leitura do cliente 7662** — sem elas não fecham `LPRT-03`/`LPRT-06`, nem o
   handshake do `wyd-net`, nem o recorte A1 do `wyd-server`; `wyd-captura`, ECAP e peer A1 já existem
   para receber a captura (`V`, 2026-12-04), e a #321 aguarda o operador e a segunda leitura.
2. **Uso do cliente 7662** — autorizado por decisão do dono em 2026-12-04, sem pedido formal; a
distribuição de conteúdo segue congelada e a captura A1 aguarda operador e segunda leitura (`LCLI-03`).
3. **Série e corte do banco (`#118`, `#121`)** — escrever o corte vertical e fechar `0030`–`0034`
   antes de trocar a série.
4. **Operação** — `#158` (staging), `#294` (reconciliar `main` com `develop` antes do release) e o
   rollback do Pages (`#144`) dependem de acesso e decisão de dono.
5. **Documentação e CI** — a documentação do `wyd-protocol` foi alinhada ao código na
   [#357](https://github.com/lucascantarelli/wyd/issues/357); o CI executa os gates e o job do portal,
   mas não substitui a prova de fio.

**CodeQL:** o Default setup analisa actions, JavaScript/TypeScript, Python e Rust. Com dez crates em `crates/` versionados desde 2026-11-26 e a CLI em `wyd-client/tools`, o job `Analyze (rust)` analisa código real e não há mais motivo para retirá-lo da análise.

`deprecated/` guarda a implementação anterior e **não é versionado**; a contagem está em
[`planejamento-0.1.0/wyd-0.1.0.md`](planejamento-0.1.0/wyd-0.1.0.md) §1.4. Ele serve
para entender comportamento e defeito; nada dele entra por cópia — se o dado não foi reverificado no
planejamento novo, é hipótese.

Distribuído sob **GNU GPL v2.0** — veja [`LICENSE`](LICENSE). Binários e assets do cliente WYD são
propriedade dos seus donos e **não** são distribuídos aqui; `wyd-client/files/` é ignorado pelo git.
