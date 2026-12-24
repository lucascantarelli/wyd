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
código nasce sob páginas `aceitas`. O `wyd-admin` entregou a fase 1 (`ADM-01`–`ADM-10`) com 11 rotas
de ação, testes de lib, cenários PostgreSQL e cobertura de linha. O portal entregou as 12 fatias
`WYDPOR-F0`–`F11`. Os crates de jogo avançaram em fatias verificáveis: `wyd-net` F1–F4, `wyd-core`
F1–F4, `wyd-server` F1–F3, `wyd-sim` F1–F3 e `wyd-bots` F1–F3. O `wyd-protocol` tem `FrameBuffer`,
enquadramento exato, checksum observável, `decode_checked` e classificação de erro, com testes verdes.
O `wyd-client` tem a CLI `wyd-captura` em `wyd-client/tools/` (membro do workspace); o cliente e seus arquivos ficam fora do repositório. O que continua
pendente para a prova de fio é a **aceitação do golden**: a captura A1 completa foi obtida em
2026-12-21 (`a1-7662-2026-12-21-01`), mas a segunda leitura independente e a anonimização seguem
pendentes (0 de 5 famílias aceitas); `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de
escopo/registro (`planejamento-0.1.0/GAP_INVENTORY.md`). O workspace Cargo único está na raiz
(`ADR-OPS-0001`); runner de migrations como serviço e ambiente de produção continuam fora.

| Existe | Não existe ainda |
|---|---|
| `planejamento-0.1.0/` com o panorama e os 13 sistemas | produção, runner de migrations como serviço e release assinada do launcher |
| site Zensical montado em `wyd-docs/` | runner de migrations como serviço e deploy de produção |
| workspace Cargo único na raiz (`ADR-OPS-0001`) com **10 pacotes** em `crates/` e um `Cargo.lock`: `wyd-db`, `wyd-launcher` (manifesto, verificação, patch, `serverlist.bin`/`sn.bin`, `Config.bin` e abertura do `WYD.exe`), `wyd-launcher-ui` (janela Tauri com página estática, menu de configuração e botão Jogar), `wyd-admin`, `wyd-server` (sondas HTTP, `/serv00.htm`, sonda UDP, controle `POST /internal/v1/control`, `wyd-capture-endpoint` e `wyd-peer-a1`), `wyd-net` (transporte, sessão única, limites, backpressure e métricas), `wyd-core` (tick/ECS, combate, classes, IA, skills e quests), `wyd-sim` (fórmulas puras de dano, acerto, drop, economia e progressão) e `wyd-bots` (QA de processo, carga e convivência) e `wyd-protocol` com codec, 198 opcodes, 28 layouts portados, 3 alvos e testes, mas 0 de 5 famílias golden aceitas | goldens de fio aceitos (captura A1 completa obtida; falta segunda leitura independente e anonimização), EPROD e produção |
| `crates/wyd-admin` com 33 `.rs`, testes de lib e 6 alvos PostgreSQL; 11 rotas de ação e 3 utilitárias | tela de administração — o admin é API interna, por contrato |
| série de **40** `.sql` em `crates/wyd-db/migrations/`, aplicada do zero num PG17 pelo runner (ledger em 40, `SCHEMA_VERSION = 40`); os dados iniciais ficam em `crates/wyd-db/seeds/` (7 arquivos, fora da série) | segunda leitura independente, anonimização e goldens de fio |
| `wyd-portal/` Next.js com as fatias F1–F11: 19 páginas (`/`, conta, notícias, rankings, WYDpedia, atlas, busca, download, personagem, mercado, admin) e 22 rotas de API; domínio em `src/dominio/`, casos de uso em `src/aplicacao/`, adaptadores em `src/adaptadores/`, sessão/argon2/TOTP em `src/auth/` e composição em `src/bootstrap/` | BFF do portal consumindo o `wyd-admin` real em produção (o E2E usa servidor HTTP falso) |
| `wyd-protocol` com codec, opcodes e payloads gerados | handshake provado por captura (goldens de fio) |
| `.github/workflows/ci.yml` roda num run por evento os checks de código, banco, documentação e segurança, a matriz PostgreSQL dos crates, a cobertura do admin, o job `portal` (npm ci, typecheck, build Next.js, migrations e E2E em PostgreSQL 17) e a imagem do site — jobs, matrizes e piso de cobertura têm dono em `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`; `pages.yml` publica o site em `develop`; `code-stable.yml` é o sinal diário e `images.yml` a sentinela semanal do digest das imagens base | empacotamento NSIS do launcher |

As contagens vigentes vivem em [`planejamento-0.1.0/wyd-0.1.0.md`](planejamento-0.1.0/wyd-0.1.0.md) §1 e em
[`planejamento-0.1.0/GAP_INVENTORY.md`](planejamento-0.1.0/GAP_INVENTORY.md). Este README não
replica contagem: aponta o dono.

O site oficial de documentação está publicado em [GitHub Pages](https://lucascantarelli.github.io/wyd/).

## Por onde começar

| Se você é… | Leia |
|---|---|
| **novo no projeto** | [`planejamento-0.1.0/wyd-0.1.0.md`](planejamento-0.1.0/wyd-0.1.0.md) — estado atual, divergências e fases |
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
wyd-docs/ # site Zensical (config, páginas e projeto uv; build via make doc-build)
wyd-portal/              # Next.js: app em src/app, módulos do plano, tests/ e public/
wyd-ops/                 # 5 Dockerfiles e scripts/ (db-init, ca, monitoring, notificacao)
crates/wyd-db/ # crate com comportamento: Cargo.toml, src/, tests/ e 40 .sql
crates/wyd-admin/        # API interna: 11 rotas de ação, banco, idempotência, log e testes PG
crates/                  # 10 pacotes do workspace único; a janela Tauri é wyd-launcher-ui
wyd-client/tools/        # CLI wyd-captura (ECAP, sessão e verificação); arquivos do cliente ficam fora do git
.vscode/                 # settings, launch, tasks e extensions para a IDE
docker-compose.yml       # todos os serviços; valores do .env; sem build:
docker-compose.override.yml  # automático: build, tag :dev e restart de dev
docker-compose.monitoring.yml  # opt-in (-f): Prometheus, Loki, Alloy e Grafana
.github/                 # workflows e actions compostas (dono: wyd-ops)
```

Dono de cada artefato, pasta reservada, regra por tipo e as exceções de raiz estão na página
autoritativa [`estrutura-de-pastas-e-modulos.md`](wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md)
§2 e §2.4. A árvore acima é só o mapa visual da raiz; `wyd-client/tools/` contém a CLI de
captura e os arquivos do cliente ficam fora do repositório.

## Variáveis de ambiente

O modelo versionado é o [`.env.example`](.env.example) da raiz; o `.env` real (ignorado pelo git)
sai dele com `cp .env.example .env`. Nenhum binário Rust carrega `.env`: fora do container as
variáveis vêm do shell, dentro dele do Compose/Dockerfile. O Next.js só lê `.env*` dentro de
`wyd-portal/`, então `wyd-portal/.env.local` é criado a partir do `.env` da raiz — a fonte
continua sendo uma só. Copie o arquivo
manualmente e não sobrescreva um `.env.local` existente sem backup.

| Grupo | Variável | Quem lê | Padrão / modelo | Quando é obrigatória |
|---|---|---|---|---|
| Portal (Next.js) | `DATABASE_URL` | `wyd-portal/tests/comum/setup.mjs` | — | DSN do papel `wyd_portal` nos testes E2E; o runtime do portal fala com o gateway `wyd-admin`, e o `db-init` do Compose (`docker compose run --rm db-init`) cria o papel e aplica a série. |
| Portal (Next.js) | `SESSION_SECRET` | `wyd-portal/src/infra/env.ts` | — | Chave HS256 do cookie: no mínimo 32 caracteres, exclusiva de cada ambiente. |
| Portal (Next.js) | `TERMS_VERSION` | `wyd-portal/src/infra/env.ts` | `2026-12-03` | Versão de consentimento gravada em `portal.person_consent`. |
| Portal (Next.js) | `MFA_KEY` | `wyd-portal/src/auth/totp.ts` | — | AES-256-GCM em hex (64 caracteres) que sela o segredo TOTP; sem ela o segundo fator responde 503. |
| Portal (Next.js) | `MARKET_JOB_TOKEN` | `wyd-portal/src/app/api/mercado/fechar/route.ts` | — | Bearer do agendador que fecha anúncios expirados; a rota não é de jogador. |
| Portal (Next.js) | `WYD_ADMIN_URL` | `wyd-portal/src/adaptadores/saida/admin/cliente.ts` | `http://127.0.0.1:7600` | Base HTTP do `wyd-admin` (contrato C4). Sem ela, custódia responde 503. |
| Portal (Next.js) | `WYD_ADMIN_TOKEN` | `wyd-portal/src/adaptadores/saida/admin/cliente.ts` | — | Token de serviço que o portal apresenta ao `wyd-admin`; em produção use `WYD_ADMIN_SERVICE_TOKEN`. |
| Portal (Next.js) | `WYD_OPS_METRICS_URL` | `wyd-portal/src/aplicacao/caso_de_uso/admin.ts` | — | Fonte das métricas de `/admin/monitoramento`; vazia, a tela mostra `não medido`. |
| Gateway (`wyd-admin`) | `WYD_GATEWAY_BIND` | `crates/wyd-admin/src/bootstrap/configuracao.rs` | `127.0.0.1:7600` | Bind das sondas e das rotas do contrato; o container fixa `0.0.0.0:7600`. |
| Gateway (`wyd-admin`) | `WYD_DB_URL_ADMIN` | `crates/wyd-admin/src/bootstrap/configuracao.rs` | — | Obrigatória: sem ela o processo recusa subir (`event=fatal motivo=dsn_ausente`). |
| Gateway (`wyd-admin`) | `WYD_ADMIN_SERVICE_TOKEN` | `crates/wyd-admin/src/bootstrap/configuracao.rs` | — | Token de serviço com papel `admin` (rotação: `_NEXT` vale ao mesmo tempo). |
| Gateway (`wyd-admin`) | `WYD_ADMIN_SERVICE_TOKEN_NEXT` | `crates/wyd-admin/src/bootstrap/configuracao.rs` | — | Segundo token de `admin` durante a rotação; vazio, só o atual vale. |
| Gateway (`wyd-admin`) | `WYD_ADMIN_SERVICE_TOKEN_MODERATOR` | `crates/wyd-admin/src/bootstrap/configuracao.rs` | — | Token com papel `moderator`: moderação, kick e broadcast. |
| Gateway (`wyd-admin`) | `WYD_ADMIN_SERVICE_TOKEN_MEMBER` | `crates/wyd-admin/src/bootstrap/configuracao.rs` | — | Token com papel `member`, existe para provar o 403 nas rotas de staff. |
| Gateway (`wyd-admin`) | `WYD_SERVER_CONTROL_URLS` | `crates/wyd-admin/src/adaptadores/saida/wyd_server/configuracao.rs` | — | Mapa `grupo:canal=https://URL` do controle do `wyd-server`; `http://` ou malformado é fatal. |
| Gateway (`wyd-admin`) | `WYD_SERVER_CONTROL_TOKEN` | `crates/wyd-admin/src/adaptadores/saida/wyd_server/configuracao.rs` | — | Bearer do endpoint interno de kick/broadcast; o mesmo valor no `wyd-server`. |
| Gateway (`wyd-admin`) | `WYD_SERVER_CONTROL_TLS_CA` | `crates/wyd-admin/src/adaptadores/saida/wyd_server/configuracao.rs` | — | CA interna (PEM) que verifica o servidor; obrigatória com destinos. |
| Gateway (`wyd-admin`) | `WYD_SERVER_CONTROL_TLS_CLIENT_CERT` | `crates/wyd-admin/src/adaptadores/saida/wyd_server/configuracao.rs` | — | Certificado de cliente (PEM) apresentado ao controle; obrigatório com destinos. |
| Gateway (`wyd-admin`) | `WYD_SERVER_CONTROL_TLS_CLIENT_KEY` | `crates/wyd-admin/src/adaptadores/saida/wyd_server/configuracao.rs` | — | Chave privada do cliente do controle; obrigatória com destinos. |
| Servidor (`wyd-server`) | `WYD_SERVER_GROUP_ID` | `crates/wyd-server/src/bootstrap/configuracao.rs` | `1` | Grupo do canal desta instância (identidade no `game.server_channel`). |
| Servidor (`wyd-server`) | `WYD_SERVER_CHANNEL` | `crates/wyd-server/src/bootstrap/configuracao.rs` | `1` | Número do canal; define IP e portas padrão quando os binds não vêm. |
| Servidor (`wyd-server`) | `WYD_SERVER_HEALTH_BIND` | `crates/wyd-server/src/bootstrap/configuracao.rs` | `127.0.0.1:7100` (+canal) | Só sondas HTTP `/health`, `/ready` e `/serv00.htm`; o controle não é servido aqui. |
| Servidor (`wyd-server`) | `WYD_SERVER_CONTROL_BIND` | `crates/wyd-server/src/bootstrap/controle_tls.rs` | `127.0.0.1:7111`/`7112` | Bind TLS 1.3 do controle administrativo; só existe com a flag `control`. |
| Servidor (`wyd-server`) | `WYD_SERVER_CONTROL_TLS_CERT` | `crates/wyd-server/src/bootstrap/controle_tls.rs` | — | Certificado PEM do servidor do controle; ausente derruba o boot (falha fechada). |
| Servidor (`wyd-server`) | `WYD_SERVER_CONTROL_TLS_KEY` | `crates/wyd-server/src/bootstrap/controle_tls.rs` | — | Chave PEM do certificado do servidor do controle; ausente derruba o boot. |
| Servidor (`wyd-server`) | `WYD_SERVER_CONTROL_TLS_CA` | `crates/wyd-server/src/bootstrap/controle_tls.rs` | — | CA interna (PEM) dos certificados de cliente; ausente derruba o boot. |
| Servidor (`wyd-server`) | `WYD_SERVER_METRICS_BIND` | `crates/wyd-server/src/bootstrap/configuracao.rs` | `127.0.0.1:9898` | `/metrics` do Prometheus. |
| Servidor (`wyd-server`) | `WYD_SERVER_GAME_BIND` | `crates/wyd-server/src/bootstrap/configuracao.rs` | `127.0.0.1:7200` | Listener TCP de jogo (o cliente 7662 ainda usa a porta fixa dele). |
| Servidor (`wyd-server`) | `WYD_SERVER_CPSOCK_BIND` | `crates/wyd-server/src/bootstrap/configuracao.rs` | `127.0.0.1:8281` | Bind do login CPSock. |
| Servidor (`wyd-server`) | `WYD_SERVER_ACCOUNTS` | `crates/wyd-server/src/bootstrap/configuracao.rs` | `crates/wyd-server/contas.dev` | Arquivo `login:hash-argon2id` do login; o hash se gera com `--hash-senha`. |
| Servidor (`wyd-server`) | `WYD_SERVER_ACCOUNTS_SEED` | `crates/wyd-server/src/bootstrap/configuracao.rs` | — | Arquivo `login:hash-argon2id` com todas as contas criadas no destino ausente; uma conta por linha, `#` comenta. |
| Servidor (`wyd-server`) | `WYD_SERVER_FEATURES` | `crates/wyd-server/src/bootstrap/configuracao.rs` | — | Lista separada por vírgula; prefixo `-` desliga (`-login,-metrics`). Vazio liga o padrão. |
| Servidor (`wyd-server`) | `WYD_DB_URL_GAME` | `crates/wyd-server/src/adaptador/saida/postgres/entrega.rs` | — | DSN do papel de jogo para drenar `ops.delivery_queue`; vazio, o worker não sobe. |
| Servidor (`wyd-server`) | `WYD_SERVER_DELIVERY_INTERVAL_MS` | `crates/wyd-server/src/adaptador/saida/postgres/entrega.rs` | `1000` | Intervalo do dreno da fila de entrega, em milissegundos. |
| Servidor (`wyd-server`) | `WYD_SERVER_DELIVERY_BATCH` | `crates/wyd-server/src/adaptador/saida/postgres/entrega.rs` | `64` | Itens por ciclo do dreno. |
| Servidor (`wyd-server`) | `WYD_CAPTURE_SEM_CLIENTE_SECS` | `crates/wyd-server/src/adaptador/captura/ecap/config.rs` | `30` | Prazo do ECAP até o primeiro cliente. |
| Servidor (`wyd-server`) | `WYD_CAPTURE_OCIOSO_SECS` | `crates/wyd-server/src/adaptador/captura/ecap/config.rs` | `20` | Prazo sem tráfego antes de o ECAP encerrar a sessão. |
| Servidor (`wyd-server`) | `WYD_CAPTURE_MAX_SESSAO_SECS` | `crates/wyd-server/src/adaptador/captura/ecap/config.rs` | `120` | Teto de duração de uma sessão de captura. |
| Banco e migrations | `WYD_DB_URL` | `wyd-ops/scripts/db-init.sh` | — | DSN do bootstrap do desenvolvimento: provisionamento, senha `test` dos papéis de runtime (`wyd_portal` incluso), série e seed DEV-ONLY. |
| Banco e migrations | `WYD_PROVISION_DSN` | `crates/wyd-db/src/bin/wyd-db/provisionar.rs` | — | Exigida por `wyd-db provision plan\|apply\|check`. |
| Banco e migrations | `WYD_MIGRATE_DSN` | `crates/wyd-db/src/bin/wyd-db/cli.rs` | — | Exigida por `wyd-db migrate up\|down`; o `db-init` do Compose aponta para `wyd_migrator`, para os `ALTER DEFAULT PRIVILEGES` de `0001` valerem. |
| Banco e migrations | `WYD_MIGRATIONS_DIR` | `crates/wyd-db/src/bin/wyd-db/cli.rs` | `crates/wyd-db/migrations` | Pasta da série `.sql` aplicada pelo runner. |
| Banco e migrations | `WYD_MIGRATE_ALLOW_SUPERUSER` | `crates/wyd-db/src/bin/wyd-db/cli.rs` | `0` | `1` autoriza migrations por superusuário. O `db-init` do Compose não precisa: aplica a série como `wyd_migrator`; o CI também não. |
| Banco e migrations | `WYD_DB_BOOT_DSN` | `crates/wyd-db/src/bin/wyd-db-boot.rs` | — | DSN do boot do banco (`wyd-db-boot`). |
| Banco e migrations | `WYD_DB_BOOT_FASES` | `crates/wyd-db/src/bin/wyd-db-boot.rs` | `0` | `1` liga o modo de fases do boot. |
| Testes PostgreSQL | `WYD_DB_TEST_URL` | `crates/wyd-db/tests/comum/mod.rs` | — | DSN do `db-test` lido pelo `psql` do host (modo CI). |
| Testes PostgreSQL | `WYD_DB_TEST_DSN` | `crates/wyd-db/tests/comum/pg.rs`, `crates/wyd-server/tests/suporte/login_comum.rs` | — | Nome próprio do caminho `sqlx`; `WYD_DB_TEST_URL` continua aceito no `wyd-db`; no `wyd-server` é fallback de `WYD_SERVER_TEST_URL`. |
| Testes PostgreSQL | `WYD_DB_TEST_CONTAINER` | `crates/wyd-db/tests/comum/mod.rs` | — | Container do `db-test` para o `psql` via `docker exec` (modo local). |
| Testes PostgreSQL | `WYD_DB_TEST_USER` | `crates/wyd-db/tests/comum/mod.rs` | `postgres` | Usuário do `psql` quando o DSN não o traz. |
| Testes PostgreSQL | `WYD_DB_TEST_DB` | `crates/wyd-db/tests/comum/mod.rs` | `wyd` | Banco do `psql` quando o DSN não o traz. |
| Testes PostgreSQL | `WYD_DB_TEST_PORT` | `docker-compose.override.yml` | `55432` | Porta publicada em loopback pelo serviço `db-test` (tmpfs). |
| Testes PostgreSQL | `WYD_ADMIN_TEST_URL` | `crates/wyd-admin/tests/sistema/conta.rs` | — | DSN superusuário para os alvos PG do `wyd-admin`. |
| Testes PostgreSQL | `WYD_SERVER_TEST_URL` | `crates/wyd-server/tests/suporte/login_comum.rs` | — | DSN superusuário dos alvos PostgreSQL/E2E do `wyd-server` (`delivery_pg`, `sessao_pg`, `sessao_processo_pg`, `troca_canal_pg` e `login_com_dsn`); `WYD_DB_TEST_DSN` também é aceito. |
| Testes PostgreSQL | `WYD_TEST_ADMIN_URL` | `wyd-portal/tests/e2e/fronteira-papel.mjs` | — | DSN superusuário do E2E de fronteira; presente, o E2E usa o banco do job. |
| Testes PostgreSQL | `WYD_ADMIN_BIN` | `wyd-portal/tests/e2e/fronteira-papel.mjs` | — | Binário do `wyd-admin` no E2E de fronteira; vazio usa `target/debug/wyd-admin`. |
| Testes PostgreSQL | `WYD_RUNNER_PG_FILHO` | `crates/wyd-db/tests/runner/runner_pg.rs` | — | Marca o processo filho do caso de runner; não definir à mão. |
| Testes PostgreSQL | `WYD_E2E_CPSOCK_BIND` | `crates/wyd-server/tests/e2e/login_do_binario.rs` | `127.0.0.1:8281` | Porta do login no E2E do binário único; não é lida por `login_com_dsn`. |
| Testes PostgreSQL | `WYD_E2E_CPSOCK_BIND_CANAL1` | `crates/wyd-server/tests/e2e/login_com_dsn.rs` | — | Endereço explícito do canal 1 no E2E com DSN; obrigatório, junto com o canal 2, para executar e não falar com o endereço de `login_do_binario` na suíte completa. |
| Testes PostgreSQL | `WYD_E2E_CPSOCK_BIND_CANAL2` | `crates/wyd-server/tests/e2e/login_com_dsn.rs` | — | Endereço explícito do canal 2 no E2E com DSN; obrigatório, junto com o canal 1, para executar os dois canais e não falar com servidor externo alheio ao banco. |
| Testes PostgreSQL | `WYD_SERVER_LOGIN_PIN` | `crates/wyd-server/tests/e2e/login_com_dsn.rs` | — | PIN da conta semeada quando `game.account.pin_hash IS NOT NULL`; o e2e envia `AccountSecure` antes da seleção. Sem esse PIN, retorna sem rodar e não zera o hash; nunca é impresso. |
| Testes PostgreSQL | `WYD_E2E_ANEXAR` | `crates/wyd-server/tests/e2e/login_do_binario.rs` | — | Anexa o E2E de login a um processo já aberto em vez de subir outro. |
| Compose e imagens | `COMPOSE_PROJECT_NAME` | `docker-compose.yml` | `wyd` | Prefixo dos containers; o `db-test` vira `wyd-db-test-1`. |
| Compose e imagens | `POSTGRES_USER` | `docker-compose.yml` | `wyd_admin` | Dono do PostgreSQL de desenvolvimento; entra no DSN do `gateway` e do `db-init`. |
| Compose e imagens | `POSTGRES_PASSWORD` | `docker-compose.yml` | — | Senha do PostgreSQL de dev e dos papéis criados pelo `db-init`. Entra sem valor no modelo: defina no `.env`; `test` é o valor das receitas de dev. |
| Compose e imagens | `POSTGRES_DB` | `docker-compose.yml` | `wyd` | Banco do PostgreSQL de dev; entra no DSN do `gateway` e do `db-init`. |
| Compose e imagens | `WYD_DB_PORT` | `docker-compose.yml` | `5432` | Porta do `db` em loopback. |
| Compose e imagens | `WYD_GATEWAY_PORT` | `docker-compose.yml` | `7600` | Porta do `gateway` no host (perfil `stack`). |
| Compose e imagens | `WYD_PORTAL_PORT` | `docker-compose.yml` | `3000` | Porta do portal no host (perfil `stack`). |
| Compose e imagens | `WYD_SERVER_CANAL1_PORT` | `docker-compose.yml` | `7101` | Porta de sondas do canal 1 em loopback e no container. |
| Compose e imagens | `WYD_SERVER_STATUS_PORT` | `docker-compose.override.yml` | `80` | Porta 80 do host em `127.0.0.1` que publica `/serv00.htm` do canal 1 para o cliente 7662. |
| Compose e imagens | `WYD_SERVER_METRICS_CANAL1_PORT` | `docker-compose.yml` | `9898` | Porta de `/metrics` do canal 1. |
| Compose e imagens | `WYD_SERVER_CANAL2_PORT` | `docker-compose.yml` | `7102` | Porta de sondas do canal 2 em loopback e no container. |
| Compose e imagens | `WYD_SERVER_METRICS_CANAL2_PORT` | `docker-compose.yml` | `9899` | Porta de `/metrics` do canal 2. |
| Compose e imagens | `WYD_PROMETHEUS_PORT` | `docker-compose.monitoring.yml` | `9090` | Prometheus em loopback (perfil `monitoring`). |
| Compose e imagens | `WYD_LOKI_PORT` | `docker-compose.monitoring.yml` | `3100` | Loki em loopback. |
| Compose e imagens | `WYD_GRAFANA_PORT` | `docker-compose.monitoring.yml` | `3001` | Grafana em loopback, anônimo `Viewer` e formulário desabilitado. |
| Launcher e bots | `WYD_LAUNCHER_DIR` | `crates/wyd-launcher-ui/src/main.rs` | — | Pasta do cliente; vazia usa a do executável (`--dir` ganha da variável). |
| Launcher e bots | `WYD_LAUNCHER_EXE` | `crates/wyd-launcher-ui/src/main.rs` | `WYD.exe` | Executável aberto pelo botão Jogar (`--exe` ganha da variável). |
| Launcher e bots | `WYD_BOTS_ALVO` | `crates/wyd-bots/src/bootstrap/configuracao.rs` | `127.0.0.1:7100` | Endereço que os bots de QA atacam (sonda de saúde por padrão). |
| Launcher e bots | `WYD_BOTS_CONEXOES` | `crates/wyd-bots/src/bootstrap/configuracao.rs` | — | Conexões do perfil de carga; vazio usa o perfil de referência. |
| Launcher e bots | `WYD_BOTS_P95_MS` | `crates/wyd-bots/src/bootstrap/configuracao.rs` | — | Teto de p95 aceito no perfil de carga; ultrapassar reprova o relatório. |
| Launcher e bots | `WYD_BOTS_CONTA` | `crates/wyd-bots/src/bootstrap/configuracao.rs` | — | Conta de teste para `login` e `movimento`; obrigatória nesses comandos. |
| Launcher e bots | `WYD_BOTS_SENHA` | `crates/wyd-bots/src/bootstrap/configuracao.rs` | — | Senha de teste para `login` e `movimento`; obrigatória nesses comandos e nunca entra em relatório. |
| Só no CI | `SLACK_CI_WEBHOOK` | `.github/workflows/ci.yml` (secret) | — | Webhook do relatório do run; sem ele o job de notificação só registra. |
| Só no CI | `PROJECT_TOKEN` | `.github/workflows/issue-status.yml` (secret) | — | PAT que sincroniza o Project V2 com o estado das issues; sem ele o job só espelha em log. |
| Só no CI | `WYD_LAUNCHER_SIGNING_KEY` | `.github/workflows/release.yml` (secret) | — | Chave de assinatura do manifesto do launcher; nunca no repositório. |
| Só no CI | `WYD_MANIFEST_PUBLIC_KEY` | `.github/workflows/ci.yml` (variable) | — | Chave pública que o CI e o executável usam para conferir a assinatura do manifesto. |

Segredo (DSN com senha, `SESSION_SECRET`, `MFA_KEY`, token de serviço, chave de assinatura) fica no
`.env` local ou em secret do GitHub; o inventário e o gatilho de rotação têm dono no
ADR-OPS-0011. A conferência de variáveis é feita em leitura e revisão.

## Documentação

O site é gerado de `wyd-docs/docs/` pelo **Zensical**, configurado por `wyd-docs/zensical.toml`
(tema, cores, Markdown permitido, busca e `strict: true`). O build estrito reprova link quebrado e
âncora inexistente. O projeto `uv` é próprio de `wyd-docs/` (`pyproject.toml` + `uv.lock`).

```bash
make doc-build # cd wyd-docs && uv run zensical build --clean --strict
make doc-serve # prévia local com recarga
```

A imagem do site é construída e publicada pelo CI (`.github/workflows/ci.yml`, job `imagem-docs`)
e `pages.yml` publica o site em `develop`. Não há serviço `docs` no `docker-compose.yml` da árvore; o site publicado é servido pelo GitHub Pages.

Hooks locais (uma vez por clone): `pip install pre-commit && pre-commit install`. Eles cobrem
higiene de texto, `make rust-fmt`, `make next-fmt`, `make rust-lint`, `make next-lint`,
`make next-typecheck`, `make rust-build` e `make next-build`; os testes ficam em
`make rust-test-unit`/`make next-test-*` e no CI. Config em `.pre-commit-config.yaml`.

> O build do site `make doc-build` roda também no Windows.

## Como o trabalho anda

1. **Medir** o que existe antes de afirmar qualquer coisa.
2. **Planejar** no sistema dono, com requisito, evidência (`V`/`H`/`P`) e lacuna com dono.
3. **Validar** pelo critério de aceite do sistema: cabeçalho, link que resolve, sem placeholder,
   sem segredo, revisão de quem não escreveu.
4. **Implementar** só depois do aceite do planejamento: uma issue por PR, teste antes, cobertura mínima
   definida em [`AGENTS.md`](AGENTS.md) §8, documentação atualizada na mesma entrega.

Mudança de arquitetura, escopo ou nomenclatura é **proposta**, não commit: o time aprova, a decisão
vira ADR com "como verificar" e a lacuna é encerrada.

## Próximos passos

O que resta não é criar estrutura: é **destravar prova externa e decisão de dono**. O estado atual e a
ordem das dependências estão em [`planejamento-0.1.0/wyd-0.1.0.md` §4 e §7](planejamento-0.1.0/wyd-0.1.0.md#4-plano-de-fases).

1. **Aceitação do golden da captura A1** — a captura completa foi obtida em 2026-12-21, mas sem a
   segunda leitura independente e a anonimização não fecham as 5 famílias golden nem o recorte A1
   do `wyd-server`; `LPRT-03`/`LPRT-06` fecharam como decisão de escopo/registro e ECAP/peer A1
   existem em `crates/wyd-server`.
2. **Uso do cliente 7662** — autorizado pelo dono, sem pedido formal; a distribuição de conteúdo segue
   congelada e a captura A1 aguarda operador e segunda leitura (`LCLI-03`).
3. **Série do banco** — a série vigente é 40 migrations (`0001`–`0040`, `SCHEMA_VERSION = 40`),
   aplicada do zero em PG17; o próximo item em aberto da fila é o catálogo de mapas/colisão
   (`C5`/`G-10`).
4. **Operação** — staging, reconciliação de `main` com `develop` antes do release e rollback do Pages
   dependem de acesso e decisão de dono.
5. **Documentação e CI** — a documentação do `wyd-protocol` está alinhada ao código; o CI executa os
   jobs de verificação e o job do portal, mas não substitui a prova de fio.

**CodeQL:** o Default setup analisa actions, JavaScript/TypeScript, Python e Rust. Com dez crates em
`crates/`, o job `Analyze (rust)` analisa código real.

Distribuído sob **GNU GPL v2.0** — veja [`LICENSE`](LICENSE). Binários e assets do cliente WYD são
propriedade dos seus donos e **não** são distribuídos aqui; ficam fora do repositório (a árvore
versiona só a CLI em `wyd-client/tools/`).
