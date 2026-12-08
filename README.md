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
#208–#217), com 11 rotas de ação, 108 testes de lib, 76 cenários PostgreSQL e cobertura de linha de
87,78% (`V`, 2026-12-01). O portal entregou as 12 fatias `WYDPOR-F0`–`F11` (F0 `#160`; F1–F11 `#161`–`#171`; PR #336) e os
crates de jogo avançaram em fatias verificáveis: `wyd-net` F1–F4, `wyd-core` F1–F4, `wyd-server` F1–F3,
`wyd-sim` F1–F3 e `wyd-bots` F1–F3 (PR #335). O `wyd-protocol` recebeu o lote de hardening #342–#356
(PR #358): `FrameBuffer`, enquadramento exato, checksum observável, `decode_checked` e classificação de
erro, com **79 testes verdes** (`V`, 2026-12-04). O `wyd-client` fechou F1 e F2 no #361: o patch da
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
| workspace Cargo único na raiz (`ADR-OPS-0001`) com **11 pacotes** e um `Cargo.lock`: `wyd-db`, `wyd-launcher` (manifesto, verificação, patch, `serverlist.bin`/`sn.bin`, `Config.bin` e abertura do `WYD.exe`), `wyd-launcher-ui` (janela Tauri com página estática, menu de configuração e botão Jogar), `wyd-admin`, `wyd-server` (sondas HTTP, `/serv00.htm`, sonda UDP, controle `POST /internal/v1/control`, `wyd-capture-endpoint` e `wyd-peer-a1`), `wyd-net` (transporte, sessão única, limites, backpressure e métricas), `wyd-core` (tick/ECS, combate, classes, IA, skills e quests), `wyd-sim` (fórmulas puras de dano, acerto, drop, economia e progressão) e `wyd-bots` (QA de processo, carga e convivência); `wyd-client/tools` com a CLI `wyd-captura` (32 testes e 86,41% de linha, no `make` e no CI desde o #341); `wyd-protocol` com codec, 198 opcodes, 23 layouts tipados, 3 alvos e 79 testes, mas nenhum handshake provado por captura | handshake de fio provado (`LPRT-03`/`LPRT-06`), EPROD e produção |
| `crates/wyd-admin` com 33 `.rs`, 108 testes de lib e 6 alvos PostgreSQL; 11 rotas de ação e 3 utilitárias | tela de administração — o admin é API interna, por contrato |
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
| **vai mexer no site** | [`wyd-docs-0.1.0.md`](planejamento-0.1.0/wyd-docs/wyd-docs-0.1.0.md) e [`guia de contribuição`](wyd-docs/docs/contribuir/index.md) |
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
docker-compose.yml       # serviço docs: consome a imagem publicada pelo CI
docker-compose.override.yml  # carregado automaticamente: serviço gate (perfil)
docker-compose.dev.yml   # opt-in (-f): build da árvore, tag :dev e perfil stack
.github/                 # workflows e actions compostas (dono: wyd-ops)
deprecated/              # referência legada, ignorada pelo git: nunca é fonte
```

Dono de cada artefato, pasta reservada, regra por tipo e as exceções de raiz estão na página
autoritativa [`estrutura-de-pastas-e-modulos.md`](wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md)
§2 e §2.4; a verificação é `make layout`. A árvore acima é só o mapa visual da raiz.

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
docker compose -f docker-compose.yml -f docker-compose.dev.yml up -d docs --build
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
