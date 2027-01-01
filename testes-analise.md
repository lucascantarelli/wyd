# Análise dos testes — 2026-12-23

> Pergunta: "quais testes existem, onde ficam, o que provam, o que está medido, o que falta e quais decisões continuam abertas?"
> Público: QA, donos dos sistemas e quem mantém o CI
> Dono: cada sistema para seus testes; `wyd-ops` para o padrão e o CI
> Base: `cargo test --workspace --exclude wyd-launcher-ui -- --list` (2026-12-26), `wyd-portal/tests/`, `.github/workflows/**`, `planejamento-0.1.0/medicao-de-cobertura-dos-oito.md`, `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md`, `planejamento-0.1.0/GAP_INVENTORY.md`
> Revisado em: 2026-12-28

**Estado:** levantamento e verificações pontuais executadas em 2026-12-23, complementadas em 2026-12-24, na revisão de olhos frescos de 2026-12-26 e nos testes de interação com `jsdom` de 2026-12-27; sem alteração de CI e sem novo commit/push. Marcadores: `V` = medido/visto, `H` = hipótese/leitura sem execução, `P` = proposta. O worktree está no branch `ops/refatoracao-completa-resolvendo-complexidades` (HEAD `0348e177`, com as mudanças da revisão sem commit).

## 1. Resumo executivo

- **Rust default:** `cargo test --workspace --exclude wyd-launcher-ui -- --list` terminou com `RC=0` e **1.527 testes** nos 10 pacotes Linux do workspace (2026-12-26, após os 4 testes novos de `wyd-launcher`); `wyd-launcher-ui` (Windows) tem 66 testes próprios em 3 arquivos e não entra no workspace Linux. Com as features PostgreSQL, somam-se **97** testes em `wyd-admin` (`sistema` com `--features pg`; total 276) e **20** em `wyd-server` (`sistema` com `--features pg`; total 447), chegando a **1.644** nos 10 pacotes Linux com `pg` (1.710 somando os 66 da UI).
- **Prova pontual da rodada de 2026-12-23:** `login_com_dsn` com a conta semeada que tem PIN passou contra PostgreSQL 17 descartável e dois servidores reais (`1 passed, 0 failed`), sem zerar o `pin_hash`; evidência em `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208`.
- **Revisão de olhos frescos de 2026-12-26 (`V`):** guarda de 300 linhas em `src/` em todos os crates, com mutação 300/301 (`wyd-admin` 5 testes de guarda, `wyd-db` 3, `wyd-captura` 2); `wyd-client/tools/src/` dividido em módulos (maior arquivo 292 linhas; `main.rs` 91) e `cargo test -p wyd-captura` 58 verdes; 4 testes novos de superfície pública em `wyd-launcher/tests/unidade/api_publica.rs` elevaram a cobertura local do `wyd-launcher` de 84,14% para **87,88%** (piso 85%); `cargo-audit audit --deny warnings` terminou com `RC=0` em 511 dependências; `cargo clippy --all-targets --all-features -- -D warnings` verde; cobertura Rust remedida com `cargo-llvm-cov 0.9.4` instalado neste host (§6.1); alvos do `Makefile` exercitados (§11).
- **O que não foi medido:** em 2026-12-28 os testes PG de `wyd-admin`/`wyd-server` rodaram contra a cópia local `wyd_test` (§14); o CI não foi rodado; `provision_pg`/`reversibilidade_pg`/`runner_pg` do `wyd-db` e o cliente 7662 real/PvP continuam bloqueados ou não exercitados (§14). O `Makefile` passou a usar `cargo test`/`cargo llvm-cov` em 2026-12-27 (sem `cargo nextest`).
- **Lacunas de teste/infra:** `wyd-protocol` e `wyd-launcher-ui` não têm entrada de cobertura no CI; ramo não tem passo em nenhum piso; `tests/` entra no denominador de `core`, `net` e `sim`; o portal agora tem testes de integração (30), de interação com `jsdom` (15) e de acessibilidade (10) e o `test:cov` mede **99,08% de linha**, acima dos 85% de `RNF-POR-006` (§4, §14), mas ainda **não há job de cobertura no CI** e a acessibilidade é verificada por CSS/SSR estático, não por navegador/axe; a falha `REC-01ERRO` da suíte de login de 2026-12-21 recebeu retry em `Open-WydJogo` (2026-12-24), mas não foi reexecutada contra o cliente real; e este branch removeu arquivos de `wyd-ops` que os workflows ainda chamam (§7).

## 2. Raio-x Rust (`V`, `cargo test --workspace --exclude wyd-launcher-ui -- --list`, 2026-12-26)

Contagem de linhas de teste listadas por pacote/alvo; `--list` sem features extras (o padrão do
workspace). Os números incluem testes inline (`#[test]`/`#[tokio::test]`) e externos.

| Pacote | Total default | Unitários (lib/bin) | Externos por alvo |
|---|---:|---|---|
| `wyd-admin` | 179 | `src/lib.rs` 151 | `contrato` 23, `guarda` 5 |
| `wyd-bots` | 79 | `src/lib.rs` 33 | `contrato` 11, `cpsock` 12, `jogo` 5, `sistema` 18 |
| `wyd-captura` (`wyd-client/tools`) | 58 | `src/main.rs` 54 | `guarda` 2, `integracao` 2 |
| `wyd-core` | 69 | `src/lib.rs` 20 | `unidade` 49 |
| `wyd-db` | 275 | `src/lib.rs` 122 + `src/bin/wyd-db` 8 | `contrato` 17, `guarda` 3, `provision` 2, `reversibilidade` 3, `runner` 8, `sistema` 78, `unidade` 34 |
| `wyd-launcher` | 175 | `src/lib.rs` 77 | `contrato` 52, `integracao` 31, `unidade` 15 |
| `wyd-net` | 78 | `src/lib.rs` 29 | `adaptador_tokio` 17, `carga` 1, `guardas` 5, `integracao` 12, `rede` 10, `sessao` 4 |
| `wyd-protocol` | 117 | `src/lib.rs` 74 | `contrato` 34, `integracao` 6, `propriedade` 3 |
| `wyd-server` | 427 | `src/lib.rs` 358 | `contrato` 21, `controle_tls` 6, `e2e` 12, `integracao` 30 |
| `wyd-sim` | 70 | `src/lib.rs` 34 | `aplicacao` 4, `cenario` 1, `contrato` 30, `propriedade` 1 |
| **Total default** | **1.527** | | |

Features PostgreSQL (não contadas no default; listadas pelos planos e pela matriz de 2026-12-23):
`wyd-admin --features pg --test sistema` = **97** (total 276 com pg); `wyd-server --features pg
--test sistema` = **20** (total 447 com pg). `wyd-launcher-ui`: 66 testes em 3 arquivos
(`tests/estado.rs` 13, `tests/comando.rs` 50, `tests/qualidade/guardas.rs` 3), sem inline, Windows-only.

Medição posterior (2026-12-27, revisão de olhos frescos): `wyd-server` passou a 449 testes de lib
(+1 teste de acesso ao baú em `testes_visibilidade/bau.rs`) e 21 de contrato; as contagens desta
seção são de 2026-12-26 e ficam como medição datada.

Observação de contagem: o texto de `GAP_INVENTORY.md` para `wyd-protocol` ainda diz 116 testes
(73 lib + 34 contrato + 6 integração + 3 propriedade), mas a lista medida hoje traz **117**
(74 lib + os mesmos 34/6/3). O dono da linha deve atualizar quando editar o inventário; a
divergência é de documentação, não de código (`V`).

### 2.1 Onde ficam os testes por nível

- **Unitários inline:** `src/**/testes.rs`/`mod.rs` (e módulos `testes_*` em `wyd-server/cpsock`)
  mais os alvos `tests/unidade.rs` de `wyd-db` e `wyd-core`/`wyd-launcher`. Todo pacote tem lib
  unitária; `wyd-captura` testa em `src/testes/{mod,canal,fechar,sessao,start}.rs` (54) e tem
  `tests/qualidade/guardas.rs` (2) e `tests/integracao.rs` (2).
- **Contrato:** `tests/contrato.rs` (ou árvore `tests/contrato/`) em `admin`, `bots`, `db`,
  `launcher`, `protocol`, `server`, `sim`; `tests/qualidade/guardas.rs` em `admin`, `db`,
  `net` e `wyd-captura`; `tests/qualidade/guardas.rs` em `protocol` e `sim`; `tests/qualidade/guardas.rs`
  também em `wyd-launcher-ui` (Windows) e `guarda` em `wyd-launcher` (`importacao.rs`).
- **Integração:** `tests/integracao.rs`/`tests/integracao/` em `captura`, `launcher`, `net`,
  `protocol`, `server`; `tests/adaptador_tokio.rs`, `rede.rs`, `sessao.rs`, `carga.rs` em `net`;
  `tests/cpsock.rs`/`jogo.rs` em `bots`; `tests/aplicacao.rs`/`cenario.rs` em `sim`;
  `tests/runner.rs`/`reversibilidade.rs`/`provision.rs` em `db`.
- **Sistema PostgreSQL:** `tests/sistema`/`tests/sistema.rs` em `db` (77 testes, exigem banco
  preparado), `admin` (97 com `--features pg`) e `server` (20 com `--features pg`, arquivos
  `delivery_pg`, `pin_pg`, `pin_processo_pg`, `sessao_pg`, `sessao_processo_pg`,
  `troca_canal_pg`).
- **E2E / processo:** `wyd-server/tests/e2e.rs` (12) e `tests/e2e/login_com_dsn.rs` +
  `pin_sem_log.rs` (e2e real contra processo, com DSN e/ou binário); `wyd-server/tests/integracao/`
  cobre `controle_http`, `http_status`, `ecap`, `peer_a1`; `controle_tls.rs` cobre TLS de controle.
  `bots_carga` no CI é prova de processo separada (não é `cargo test`).
- **Propriedade:** `wyd-protocol/tests/propriedade.rs` (3) e `wyd-sim/tests/propriedade.rs` (1).
- **Suporte compartilhado:** `wyd-server/tests/suporte/login_comum.rs` (handshake, `frame_pin`,
  `ler_resposta` com timeout de 10 s) e `tls_comum.rs`; não são alvos próprios.

## 3. E2E `login_com_dsn` com PIN (`V`, 2026-12-23)

**Arquivo/ajuste:** `crates/wyd-server/tests/e2e/login_com_dsn.rs`, `tests/suporte/login_comum.rs`,
`tests/e2e/pin_sem_log.rs` e `tests/sistema/pin_processo_pg.rs` (os dois últimos passaram a
reutilizar `frame_pin`). O e2e consulta `game.account.pin_hash`; quando não é nulo, exige
`WYD_SERVER_LOGIN_PIN` e envia `AccountSecure` antes da seleção. Sem o PIN, **retorna sem rodar e
sem alterar o banco**; o hash nunca é zerado no banco descartável. `ler_resposta` usa timeout de
10 s para não travar em silêncio.

**Execução:** `cargo test -p wyd-server --features pg --test e2e login_com_dsn`, após
`cargo fmt --all`, contra PostgreSQL 17 descartável (migrações + seeds) e dois processos reais do
`wyd-server` (canais 1 e 2), conta semeada `teste01` com PIN `4321` (valor fornecido só via
`WYD_SERVER_LOGIN_PIN`, nunca impresso).

**Resultado:** `1 passed, 0 failed`; os dois canais registraram
`event=pin result=ok account=teste01 mode=conferido change=0`; o banco depois tinha
`pin_hash_configurado=true`, `sessões_restantes=0`, `auditoria_pin=33`. O container e os
temporários foram removidos.

**Evidência:** `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208`
(`e2e-login-com-dsn.log`, `.rc`, `migrate.log`, `provision.log`, `seeds.log`,
`servidor-canal1.log`, `servidor-canal2.log`, `banco-depois.txt` com
`pin_hash_configurado=true`, `sessões_restantes=0`, `auditoria_pin=33`).

**Limites:** o teste continua dependendo de servidores já em execução e de DSNs/endereços
explícitos por variável; não sobe o processo sozinho. O caso `pin_sem_log` é um teste separado de
que o PIN não aparece em log.

## 4. Portal (`V` inspeção de `wyd-portal/tests/`; execução documentada)

| Nível | Arquivos/estado | Prova |
|---|---|---|
| Unitário | `tests/qualidade/guarda.test.ts`, `gateway-sessoes.test.ts`, `gateway-http.test.ts`, `password.test.ts`, `dominio-auth.test.ts`, `adaptadores.test.ts`, `casos-de-uso.test.ts` — 7 arquivos, 60 testes (`V` 2026-12-28: `npm run test:cov` 115 verdes no total; `gateway-http.test.ts` 14) | validação, papel, hash Argon2 real, TOTP/staff/sessão, domínio, adaptadores HTTP/gateway, casos de uso, guarda de 300 linhas e erros |
| Interação | `tests/interacao/componentes-cliente.test.tsx` — 1 arquivo, 15 testes (`V` 2026-12-27: dentro dos 114 do `make next-cov`; arquivo com `@vitest-environment jsdom`) | handlers de `submit`/`click` dos formulários cliente (Login, Register, Recover, Reset, Verify, LogoutButton, ApiForm, ActionButton) e `useEffect`/`click` do ThemeToggle, com `fetch` e `window.location` falsos; `jsdom` 31.3.0 em `devDependencies` |
| Contrato | `tests/contrato/abuso-auth-portal.mjs`; roteiro `npm run test:contrato:abuso` no CI (`V` 2026-12-26: `make next-test-integration` verde, 4 testes) | envelope/status e abuso de auth |
| E2E Node | `tests/e2e/` com 12 scripts `.mjs` (admin, atlas, busca, fronteira-papel, home, item, mercado, noticias, personagem, planejamento, rankings, run) + `comum/setup.mjs` | F1–F11 contra `wyd-admin` real e PostgreSQL 17; fronteira `wyd_portal` com `42501`/`coin=0`/`201`; `V` 2026-12-28: `fronteira-papel.mjs` e `run.mjs` verdes contra `wyd_test` (§14) |
| E2E UI | `tests/e2e/ui.spec.ts` (Playwright) e `tests/smoke/portal-admin.spec.ts` | tela → gateway → banco/admin; member recebe 403; smoke de UI |
| Integração | `tests/integracao/rotas-auth.test.ts` (5), `rotas-conta-admin.test.ts` (6), `rotas-mercado.test.ts` (4) e `paginas.test.tsx` (15) + helper `tests/comum/upstream.ts` — 4 arquivos, 30 testes (`V` 2026-12-26: `make next-test-integration` 30 verdes + 4 do contrato de abuso); usam servidor HTTP falso do `wyd-admin`, `vi.mock` de sessão/staff e `NextResponse`/`Request` reais | rotas de auth/conta/admin/mercado, páginas públicas, conta, admin, mercado e componentes via SSR (`renderToStaticMarkup`) |
| Acessibilidade | `tests/acessibilidade/acessibilidade.test.tsx` — 1 arquivo, 10 testes (`V` 2026-12-26: dentro dos 99 do `make next-cov`; sem script dedicado) | contraste WCAG dos tokens nos temas escuro/claro (texto ≥4,5:1; foco ≥3:1), `:focus-visible`, `prefers-reduced-motion`, alvo mínimo de 44 px, `lang="pt-BR"`, marcos/`aria-label`, campos rotulados e botões com `type`/nome em formulários SSR |
| Cobertura | `make next-cov` / `npm run test:cov` (`V` 2026-12-28): **99,08% de linha**, 98,64% statements, 93,09% ramos e 99,74% funções, com **115 testes** (13 arquivos: 60 unitários, 15 de interação, 30 de integração e 10 de acessibilidade); `src/componentes/` 100% de linha; **sem job de cobertura no CI** | acima dos **85%** de `RNF-POR-006`; lacuna `T-6` permanece aberta pelo CI, acessibilidade sem navegador/axe e integração sem Next/PostgreSQL reais |

O CI `portal` roda typecheck, casos de abuso, build Next.js, preparo de papéis/migrações como
`wyd_migrator`, `wyd-admin`, E2E de planejamento, E2E de fronteira e UI Playwright. O plano do
portal já tem arquivos em `tests/integracao/`, `tests/interacao/` e `tests/acessibilidade/`;
`npm run test:integration` roda as 30 provas de integração e `npm run test:cov` roda as quatro camadas (115 testes). O arquivo de interação declara `@vitest-environment jsdom` e usa `jsdom`
31.3.0 como `devDependency`; os demais continuam no ambiente `node`. Para o
`.jsx` de `src/app/page.jsx` e `layout.jsx` resolver o alias `@/`, `vitest.config.ts` ganhou
`resolve.alias` para `./src` (configuração de teste, sem mudar produção).

## 5. Automação do cliente (`V` execuções de 2026-12-20/21/23)

| Conjunto | Último resultado conhecido | Fonte/observação |
|---|---|---|
| `login/testes-login.ps1 -Conjunto todos` | 2026-12-21 00:08: `total=49 PASS=44 FALHA=1 LIMITE=3 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=1` | Falha `REC-01ERRO` (`Caso recusa-conta`: `processo nao apareceu: WYD`); sessão `recusa-conta-001025` com 0/0 bytes, `Completa=false Motivo=stop`, originais restaurados. Limites: `LOG-08`, `LOG-12`, `REC-03B` |
| `login/testes-login.ps1 -Conjunto pin` | 2026-12-20 21:40: `total=19 PASS=19`, `EXIT=0` | Retry instrumentado; 0 `login-clique-repetido` |
| `login/testes-login.ps1 -Conjunto pin -TrocaPin` | 2026-12-20 20:41: `total=23 PASS=23`, `EXIT=0` | `PIN-09` alterou PIN pelo fluxo real e restaurou |
| `login/simular-demora-proxying.ps1` | 2026-12-21 07:19: `EXIT=0`, 2 cenários `PASS` | Retry com `status`/`proxying` atrasados; controlador/eventos simulados, login/foco/clique stubs |
| Interrupção Restart | 2026-12-23: `wrapper_rc=130`, `pronto=True`; recuperação ok | Evidência `.../recuperacao-interrupcao-20261223-204124` |
| Interrupção visibilidade | 2026-12-23: `wrapper_rc=143`, `pronto=True`; recuperação ok | Mesma evidência; A e B restaurados |
| Recuperação isolada do relay | 2026-12-23: `ok=True processos_restantes=0 relay_parado=True` | pidfile/estado removidos, relay morto, hashes preservados |

Esses testes são de operador/Windows (cliente 7662 real, OCR, tela e banco local), não de CI
Linux. O `REC-01ERRO` é a única falha aberta conhecida na lista completa de 49 casos; o limite
`REC-03B` (`Falha ao tentar conectar.` sem mensagem após `peer_eof`) e os limites de campo longo
(`LOG-08`, `LOG-12`) estão documentados no README de login.

## 6. Cobertura e CI

### 6.1 Cobertura remedida em 2026-12-26 (`V`, `cargo-llvm-cov 0.9.4` local)

Comando: `cargo llvm-cov --workspace --exclude wyd-launcher-ui --all-targets --ignore-run-fail --lcov --output-path /tmp/lcov.info`, com agregação por crate no recorte de `_cobertura.yml` (o `--ignore-filename-regex` do CI foi reproduzido na agregação do LCOV). Sem cobertura de ramo (LCOV `BRF/BRH` = 0; o CI também não tem piso de ramo). A execução de cobertura rodou 1.523 testes default (antes dos 4 testes novos de `wyd-launcher`): 1.432 passaram nos alvos saudáveis e 9 nos alvos de banco; 82 falharam nos quatro alvos do `wyd-db` que exigem PostgreSQL (`provision` 2, `reversibilidade` 1, `runner` 8, `sistema` 71, com 7 passes neste último). Os testes com `--features pg` de `wyd-admin`/`wyd-server` não rodaram.

| Crate | Meta do plano | Piso/entrada no CI | Medido 2026-12-26 (local) | Situação |
|---|---|---|---|---|
| `wyd-core` | 85% linha, 80% ramo | 85% linha (`--all-targets`) | **98,46%** linha (1021/1.037) | acima do piso; ramo sem passo; `tests/` no denominador (`D6`) |
| `wyd-net` | 85% linha, 80% ramo | 85% linha (`--all-targets`) | **91,32%** linha (1347/1.475) | acima do piso; ramo sem passo; `tests/` no denominador (`D6`) |
| `wyd-db` | 85% | banco PostgreSQL, piso 85% | 30,80% linha (3105/10.081) **sem banco**; 4 alvos de banco falharam sem DSN | não comparável ao piso neste host; último valor válido documentado: 88,28% (CI, 2026-12-07) |
| `wyd-server` | 85% linha, 80% ramo | 85% linha, sem `bin`/`main`/`bootstrap` | **93,32%** linha (16036/17.184) | acima do piso; ramo sem passo |
| `wyd-admin` | piso de ADM-09 | banco PostgreSQL, piso 85% | 54,77% linha (4179/7.630) sem `--features pg` | não comparável ao piso sem PostgreSQL |
| `wyd-protocol` | 85% linha manual, 100% opcodes | **sem entrada** (`Q7=A` decide criar com gerado fora) | **97,46%** linha no `src/` sem `gerado/` (2652/2.721) | acima da meta manual; `D3` aberta no CI |
| `wyd-sim` | **90%** linha, 85% ramo | 85% linha (`--all-targets`) | **99,61%** linha (512/514) | acima da meta de 90%; `D1` no CI |
| `wyd-bots` | 80% linha, 75% ramo | 85% linha (`--all-targets`, sem `bin`/`main`) | **88,23%** linha (1327/1.504) | acima dos pisos; `D2` no CI |
| `wyd-launcher` | 85% linha, 85% ramo | 85% linha (sem `src/bin/`) | **87,88%** linha (1928/2.194) após 4 testes novos; era 84,14% (1846/2.194) | abaixo do piso antes da correção; acima depois; ramo sem passo |
| `wyd-launcher-ui` | 70% linha | **sem entrada** (`Q8=A` decide entrada sem WebView) | não medido (Windows-only) | `D4` aberta na execução |
| `wyd-captura` | sem piso na matriz | n/a | 86,48% linha (2150/2.486) no `src/` | informativo |

`D5` (ramo sem passo em seis crates) e `D6` (`tests/` dentro da conta em core/net/sim) seguem sem
correção no CI. O portal não tem job de cobertura (`npm run test:cov` sem entrada) e mede
**99,08%** de linha, acima do piso de 85%, pelos 115 testes do Vitest (§4, §14).

### 6.2 Jobs de CI observados (`V` leitura de `ci.yml` e `_cobertura.yml`)

- `fmt` (formatação por crate/OS), `verify` (`clippy+unit` matriz), `cli` (`wyd-captura`),
  `scripts` (`node --test` do `wyd-ops`, ruff, shellcheck, prova do domínio), `coverage` (reusable
  com matriz linha + banco), `bots_carga`, `launcher_teste`/`launcher_release`,
  `pg` (matriz de banco), `dr`, `compose-db`, `gate-docs`, `audit e deny`, `portal`, mais
  `actionlint` e revisão de dependência.
- O CI usa **`cargo test`**. Em 2026-12-27 o `Makefile` foi alinhado ao CI: os alvos
  `rust-test-unit`/`rust-test-integration`/`rust-test-e2e` usam `cargo test` e os alvos
  `rust-cov`/`rust-cov-html` usam `cargo llvm-cov` sem `nextest`; `cargo-llvm-cov 0.9.4` está
  instalado localmente e mediu a cobertura (§6.1).
- `py-cov` existe no `Makefile` (`.PHONY` e alvo) e rodou em 2026-12-26: 85% total e 99%
  domínio, acima dos pisos de 80% e 90%.

### 6.3 Documentação/ops

`make doc-build` usa Zensical `--strict` (alvo local em `wyd-docs/`). Desde 2027-01-01 o action
`docs-check` roda só `uv sync --frozen` + `uv run --frozen zensical build --clean --strict` em
`wyd-docs/`; o gate de domínios do `wyd-ops` foi removido por decisão do dono e não voltará. Ver a
seguir a divergência deste branch.

## 7. Divergência crítica de infraestrutura neste branch (`V` worktree; `H` falha de CI)

O commit local `6f0c0e4b` removeu, entre outros, `wyd-ops/pyproject.toml`, `wyd-ops/tests/node/`,
`wyd-ops/scripts/ci/shellcheck.sh`, `db-prepare.sh`, `apply-series.sh`, `wyd-ops/deny.toml` e
`wyd-ops/scripts/dr/drill-backup-restore.sh`. Nenhum desses arquivos existe no HEAD atual
(`0348e177`), mas `ci.yml`, `docs-check` e o `Makefile` continuam a referenciá-los:

| Referência no workflow/action | Arquivo/caminho chamado | Estado no HEAD |
|---|---|---|
| job `scripts` — Testes dos scripts | `wyd-ops/tests/node/*.test.mjs` | ausente (diretório e testes) |
| job `scripts` — Ruff | `uv sync --project wyd-ops --frozen` + `uv run ... ruff` | `wyd-ops/pyproject.toml`/`uv.lock` ausentes |
| job `scripts` — shellcheck | `wyd-ops/scripts/ci/shellcheck.sh` | ausente |
| job `scripts` — prova do domínio | antigo gate de domínios removido em 2027-01-01; a verificação de scripts agora é Node, Ruff e shellcheck | resolvido |
| `docs-check` (check `gate-docs`) | removido em 2027-01-01: agora usa `wyd-docs/` (`uv sync --frozen` + Zensical estrito) | resolvido |
| job `analise` | `cargo deny --config wyd-ops/deny.toml ...` | `deny.toml` ausente |
| job `dr` | `wyd-ops/scripts/dr/drill-backup-restore.sh` | ausente |
| job `pg` / `portal` | `db-prepare.sh`, `apply-series.sh` | ausentes |

Esses arquivos existem em `origin/develop` (por exemplo `wyd-ops/tests/node/notificacao.test.mjs`
e `e2e-fronteira.test.mjs`), o que indica remoção nesta branch de refatoração sem atualização dos
workflows. Consequência (`H`, não executei CI): os jobs citados não podem passar neste HEAD;
localmente não é possível reproduzir `node --test`, `ruff`, `gate` nem `shellcheck` do CI. Não
alterei CI, `Makefile` ou `wyd-ops` (restrição da revisão). Decisão do dono: restaurar os arquivos
de `origin/develop` ou atualizar workflows/Makefile; até lá, esta seção registra o bloqueio.

## 8. Achados de contratos, segurança, logs e fixtures

- **Segredos:** `.env` não foi lido; o PIN do e2e veio de `WYD_SERVER_LOGIN_PIN` e não foi impresso;
  os logs das execuções revisadas não contêm senha/PIN em claro (o relay registra metadados de
  frames e o frame `Restart`, não o corpo de login/PIN). `contas.log` contém somente logins.
- **Banco:** o e2e usa banco descartável e não zera `pin_hash`; as sessões terminam com
  `released_at`/`released_reason='disconnect'` e o teste confere a gravação de posição/versão.
- **Fixtures/dados:** o banco de desenvolvimento `wyd-db-1` não foi tocado; o exercício de
  interrupção usou container PostgreSQL 17 temporário, removido ao fim.
- **Contratos:** a matriz de contratos entre os oito planos não tem decisões abertas na §4
  (respondidas em 2026-12-14); `LPRT-03`/`LPRT-06` fecharam como escopo/registro, mas 0 de 5
  famílias golden foram aceitas (falta segunda leitura independente e anonimização).
- **Documentação:** `README.md` e `plano-de-testes` do `wyd-server` foram atualizados nesta rodada
  para refletir 40 migrations, 28 layouts, `WYD_SERVER_LOGIN_PIN` e evidência do e2e com PIN.

## 9. Decisões e lacunas abertas

| # | Decisão/lacuna | Opções | Recomendação (`P`) | Dono |
|---|---|---|---|---|
| T-1 | Dono da fixture central (`estrategia-de-testes` §11) | A sistema dono do domínio; B `wyd-ops` padrão transversal; C crate comum | **decidido em 2026-12-23: A domínio + B padrão** (`estrategia-de-testes.md` §11.2) | `wyd-ops` + donos |
| T-2 | Ferramenta/dono do E2E | A Playwright no portal + Rust nos demais; B tudo Rust; C tudo Playwright | **decidido em 2026-12-23: A** (`estrategia-de-testes.md` §11.3) | `wyd-ops` + sistemas |
| T-3 | Escopo de teste de propriedade | A só fórmulas determinísticas do sim; B também parser/protocolo; C todos | **decidido em 2026-12-23: A primeiro, depois B** (`estrategia-de-testes.md` §11.4) | `wyd-ops` + `wyd-sim` |
| T-4 | `Action.speed` (`wyd-server/lacunas.md` §41) | A manter `speed` fixo; B derivar de `attack_run` (clamp 1..6); C só medição no cliente | **decidido e implementado em 2026-12-24: B** (`dominio/velocidade.rs`, `SessoesDoCanal::attack_run_da_sessao`, log de divergência, resposta com speed efetivo; `cargo test -p wyd-server --lib` 356/356 na época, 358/358 em 2026-12-26). Restam a medição §41.4 no cliente e a execução dos testes com `--features pg` | `wyd-server` + produto |
| T-5 | Arquivos `wyd-ops` removidos no branch × workflows | A restaurar de `origin/develop`; B atualizar workflows/Makefile; C manter e registrar bloqueio | **decidido em 2026-12-23: C — só registrar bloqueio agora**; não alterar CI nesta rodada | dono do branch/`wyd-ops` |
| T-6 | Suítes do portal: integração, interação, acessibilidade, cobertura | A implementar `tests/integracao` e `tests/acessibilidade`; B declarar fora da 0.1.0; C começar por acessibilidade | **A implementada em 2026-12-26 e ampliada em 2026-12-28**: `tests/integracao` tem 30 testes (rotas, páginas e componentes via SSR/upstream falso), `tests/interacao` tem 15 testes em `jsdom` (handlers de `submit`/`click` e `useEffect` de tema), `tests/acessibilidade` tem 10 testes de contraste/foco/semântica e `make next-cov` mede **99,08% de linha** (98,64% statements, 93,09% ramos, 99,74% funções), acima dos 85% de `RNF-POR-006`, com 115 testes verdes e `src/componentes/` em 100% de linha. **Permanece aberto**: sem job de cobertura no CI; acessibilidade verificada por CSS/SSR estático, sem navegador, teclado, leitor de tela ou axe; integração não usa Next/PostgreSQL reais (o E2E Node cobre portal→admin→PostgreSQL reais, §14) | `wyd-portal` + `wyd-ops` |
| T-7 | `Makefile` × CI (`nextest`/`llvm-cov`/`py-cov`) | A alinhar Makefile ao CI (`cargo test`); B instalar nextest/llvm-cov e usar no CI; C remover alvos mortos | **A aplicada em 2026-12-27**: `rust-test-*` usam `cargo test` e `rust-cov*` usam `cargo llvm-cov`, sem `nextest`; `py-cov` tem alvo e roda; CI intacto | `wyd-ops` |
| T-8 | Falha `REC-01ERRO` e limites de `testes-login` | A investigar a falha de processo; B declarar limite conhecido; C repetir a suíte completa antes de fechar | **decidido em 2026-12-23: A — investigar com log**. Investigado em 2026-12-24: a sessão `recusa-conta-001025` abriu ECAP mas o launcher não abriu `WYD` em 25 s; `Open-WydJogo` ganhou retry de clique com refoco (~7 s) dentro do mesmo teto. Falta reexecutar no cliente real (servidor local ausente); ver §12 e `automacao-analise.md` §9 | `wyd-client` (automação) |
| T-9 | Cobertura do `wyd-protocol` e `wyd-launcher-ui` no CI | A criar entradas conforme `Q7`/`Q8`; B adiar para a fase de fechamento | A quando o CI puder ser alterado; hoje `Q7`/`Q8` já decidiram A | `wyd-ops` |
| T-10 | Monitoramento/staging/segredos/alertas (`baseline-seguranca-monitoramento-deploy.md` §8) | ver documento | manter decisões recomendadas do baseline; não bloqueiam código 0.1.0 | `wyd-ops`/dono |

As demais pendências externas (`GAP_INVENTORY.md`, `A11`/`A20`/`M21`, `G-01`–`G-20`, captura A1 e
golden) não são testes que possam ser fechados nesta revisão; as decisões `P-1`–`P-8` de
`wyd/referencia-externa-2026-11.md` §9 foram decididas pelo dono em 2026-12-26 e não bloqueiam código.

## 10. Evidências e verificações desta rodada

| Evidência | Onde |
|---|---|
| E2E `login_com_dsn` com PIN (`1 passed`; logs `event=pin result=ok`; banco preservado) | `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208` |
| Interrupção Restart (`SIGINT`) + visibilidade (`SIGTERM`) + limpeza | `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\recuperacao-interrupcao-20261223-204124` |
| Recuperação isolada do relay (`relay_parado=True`, pidfile/estado removidos) | saída registrada nesta rodada e em `planejamento-0.1.0/wyd-server/lacunas.md` §44 |
| Lista de testes default (`cargo test --workspace --exclude wyd-launcher-ui -- --list`, 2026-12-26, 1.527 testes) | comando reproduzível; saída temporária em `/tmp/list-full.txt` (fora do repo) |
| Sintaxe: `bash -n`, `py_compile`, parser PowerShell 5.1 (`PS_CHECK erros=0`) | scripts revisados em `wyd-client/automacoes/client/` |
| `cargo fmt --all -- --check` / `git diff --check` / `make doc-build` | verdes em 2026-12-26 (`No issues found`, ~40 s); `fmt` também coberto pelo hook |
| `pre-commit run --all-files` | todos os 12 hooks `Passed` (format/lint/typecheck/build Rust e Next.js, whitespace/EOF/YAML/JSON/merge); sem supressão |
| Plano de migração Python aprovado + F1 (15 testes, cobertura 95%, ruff/mypy) | `planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md`; `wyd-client/automacoes/` |
| `Action.speed` opção B (2 testes de domínio + 3 de movimento; `cargo test -p wyd-server --lib` 358/358 em 2026-12-26) | `crates/wyd-server/src/dominio/velocidade.rs`; `lacunas.md` §41.5 |
| `REC-01ERRO`: retry em `Open-WydJogo`; parser PowerShell/ASCII | `testes-analise.md` §5; `comum/wyd-comum.ps1` |
| Guarda de 300 linhas em `src/` em todos os crates, com mutação 300/301 (`wyd-admin` 5, `wyd-db` 3, `wyd-captura` 2 testes de guarda) | `cargo test -p wyd-admin --test qualidade` (5/5), `-p wyd-db --test qualidade` (3/3), `-p wyd-captura --test qualidade` (2/2) |
| `wyd-captura` dividido em módulos: maior `src/` 292 linhas (`adapters.rs`), `main.rs` 91; testes em `src/testes/` | `cargo test -p wyd-captura` 58/58; clippy `-D warnings` verde |
| `cargo-audit audit --deny warnings` em 511 dependências | `RC=0`, 0 vulnerabilidades e 0 avisos |
| Cobertura Rust local (`cargo-llvm-cov 0.9.4`, 2026-12-26) | §6.1; `wyd-launcher` 84,14% → 87,88% com `tests/unidade/api_publica.rs` |
| Alvos do `Makefile` exercitados (2026-12-26) | §11 |
| Portal `npm run test:cov` (2026-12-28) | 115 testes verdes (13 arquivos: 7 unitários/60, 1 interação/15 em `jsdom`, 4 integração/30, 1 acessibilidade/10); **99,08% de linha**, 98,64% statements, 93,09% ramos e 99,74% funções; `src/componentes/` 100%; acima dos 85% de `RNF-POR-006` (`V`); E2E `fronteira-papel`/`run.mjs` verdes (§14) |
| Portal `make next-test-unit` e `make next-test-integration` (2026-12-26) | 59 testes unitários verdes (7 arquivos); 30 de integração verdes (4 arquivos) + 4 do contrato de abuso; `next-typecheck`, `next-fmt` e `next-lint` com `RC=0` (`V`) |
| Portal `jsdom` + testes de interação (2026-12-27) | `jsdom` 31.3.0 em `devDependencies`; `tests/interacao/componentes-cliente.test.tsx` com 15 testes verdes; `next-fmt` (169 arquivos), `next-lint` (169 arquivos) e `next-typecheck` com `RC=0` (`V`) |

## 11. Alvos do `Makefile` exercitados em 2026-12-26 (`V`)

| Alvo | Resultado |
|---|---|
| `help` | `RC=0`; lista os alvos e confere `.PHONY` sem órfão |
| `rust-fmt`, `rust-lint`, `rust-build` | `RC=0`; clippy com `-D warnings` verde |
| `rust-test-unit`, `rust-test-integration`, `rust-test-e2e` | alinhados a `cargo test` em 2026-12-27 (sem `nextest`); ver execução no §13 |
| `rust-cov`, `rust-cov-html` | alinhados a `cargo llvm-cov` sem `nextest` em 2026-12-27; cobertura medida em §6.1 |
| `rust-test-doc` | `RC=0`; 0 testes de documentação |
| `doc-build` | `RC=0`; `No issues found` (Zensical `--strict`, ~40 s) |
| `doc-serve` | inicia em `http://localhost:8000` e foi encerrado pelo timeout (`143` esperado) |
| `next-fmt`, `next-lint`, `next-typecheck`, `next-build` | `RC=0` (`next-fmt`/`next-lint`/`next-typecheck` reexecutados em 2026-12-27 após os testes de interação; `next-build` da rodada anterior) |
| `next-test-unit`, `next-test` | `RC=0`; 60 testes unitários (7 arquivos); a suíte completa equivalente (`vitest run`, 115 testes) é exercitada por `next-cov` |
| `next-test-integration` | `RC=0`; 30 testes de integração (4 arquivos) e 4 do contrato de abuso |
| `next-cov` | `RC=0`; 115 testes (13 arquivos) e 99,08% de linha (acima dos 85% de `RNF-POR-006`, §4) |
| `next-test-e2e` | `RC=2`; `DATABASE_URL é obrigatória para o E2E` |
| `py-sync`, `py-fmt`, `py-lint`, `py-typecheck` | `RC=0` |
| `py-test` | `RC=0`; 522 testes |
| `py-test-windows` | `RC=0`; 529 testes |
| `py-cov` | `RC=0`; 85% total e 99% domínio (pisos 80% e 90%) |
| `db-seeds-check` | `RC=0`; 7 consultas em 0 e contagens estáveis na segunda execução |
| `docker-deploy-local` | não executado: alvo de deploy local (sobe containers e altera o banco do compose) |

## 12. O que não foi verificado

- A suíte default completa foi exercitada em 2026-12-26 pela cobertura (1.523 testes antes dos 4 novos de `wyd-launcher`): 1.432 passaram nos alvos saudáveis e 9 nos alvos de banco; 82 falharam nos quatro alvos do `wyd-db` sem DSN (`provision` 2, `reversibilidade` 1, `runner` 8, `sistema` 71, com 7 passes neste último). `cargo test -p wyd-launcher` passou depois dos 4 testes novos (175 no total); os testes com `--features pg` de `wyd-admin`/`wyd-server` não rodaram; não há afirmação de que os alvos de banco passaram.
- `cargo-llvm-cov 0.9.4` foi instalado e usado na remedição; `cargo-nextest` não é mais exigido, porque o `Makefile` passou a usar `cargo test` e `cargo llvm-cov` (2026-12-27). As coberturas do `wyd-db` (30,80% sem banco) e do `wyd-admin` (54,77% sem `--features pg`) não validam os pisos; a do `wyd-launcher-ui` é Windows-only.
- `make doc-build`/CI: `doc-build` verde local; os workflows com referências ausentes de `wyd-ops` não foram corrigidos por restrição de escopo; o CI não foi rodado.
- O portal mede 99,08% de linha pelo `npm run test:cov`, acima do piso de 85% de `RNF-POR-006`, com 115 testes (60 unitários, 15 de interação, 30 de integração e 10 de acessibilidade) e `src/componentes/` em 100% de linha. Os handlers de `submit`/`click` e o `useEffect` do tema são exercitados com `jsdom` 31.3.0, `fetch` e `window.location` falsos, não em navegador real. A acessibilidade continua medida por contraste dos tokens CSS, foco visível, movimento reduzido, alvo mínimo e HTML SSR (labels, botões, marcos), sem navegador real, teclado, leitor de tela ou axe. A integração usa upstream HTTP falso e mocks de sessão/staff/navegação, não Next/PostgreSQL reais. Continua sem job de cobertura no CI; em 2026-12-28 os E2E Node `fronteira-papel.mjs` e `run.mjs` passaram contra portal/`wyd-admin`/`wyd_test` reais (§14).
- O cliente 7662 não foi reexecutado em todos os fluxos de UI após a consolidação dos scripts; a prova é o exercício de interrupção/recuperação e a análise estática/sintática.
- A falha `REC-01ERRO` de 2026-12-21 foi investigada e recebeu retry em `Open-WydJogo`, mas não foi reproduzida nem reexecutada contra o cliente/servidor reais nesta rodada (o canal 1 não estava ativo e `.env` não pode ser lido); ver `automacao-analise.md` §9.
- A F1 Python foi executada (`15 passed`, cobertura 95%, ruff/mypy verdes; 522 testes em `make py-test` e 529 em `make py-test-windows`) e o `Action.speed` B foi implementado (`cargo test -p wyd-server --lib` 358/358); restam F2–F7, a execução dos testes `--features pg` (e2e/sistema) e a medição real §41.4.
- **Atualização 2026-12-28:** os testes PG de `wyd-admin`/`wyd-server` rodaram contra `wyd_test` (§14); os alvos destrutivos do `wyd-db` (`provision_pg`, `reversibilidade_pg`, `runner_pg`) seguem condicionados ao ambiente; o cliente 7662/PvP não teve PASS completo.

## 13. Revisão de olhos frescos (2026-12-27)

- `Deposit`/`Withdraw` passaram a exigir HT ou NPC `merchant=2` na vista, como `TradingItem`; sem
  acesso respondem `CloseCargo` sem ler nem persistir. Teste novo
  `deposito_e_saque_exigem_guarda_na_vista_ou_skill_ht`; `cargo test -p wyd-server --lib bau` 26/26.
- `Makefile` alinhado ao CI: `rust-test-*` usam `cargo test` e `rust-cov*` usam `cargo llvm-cov`,
  sem `nextest`; `make help` verde.
- `pre-commit run --all-files` 12/12 verdes; `cargo test -p wyd-server --lib` 449 e `--test contrato`
  21; `make doc-build` verde. Sem commit/push e sem alteração de CI.

## 14. Rodada 2026-12-28: banco local, E2E, qualidade e cobertura

### 14.1 Banco local e testes executados (`V`)

- **Banco local, sem ambiente descartável:** os testes que usam PostgreSQL rodaram contra o
  PostgreSQL 17 local do Compose. Para proteger o banco de desenvolvimento `wyd` dos testes
  destrutivos (`TRUNCATE`/migrations), foi usada uma cópia local `wyd_test` no mesmo servidor
  (`createdb` + `pg_dump wyd | psql`); `wyd` ficou intacto (`game.account` = 16). Os DSNs vieram
  somente de variáveis exportadas do `.env`, sem imprimir valores; nenhum container descartável
  foi criado.
- **Rust default:** `cargo test --workspace --exclude wyd-launcher-ui --locked --lib --bins` →
  RC=0, **1.156 passed** em 19 alvos (`/tmp/wyd_test_default2.log`).
- **`wyd-server` com PostgreSQL (`--all-features`):** contrato 21, e2e 12, integracao 31,
  sistema 36 = **100 passed**, RC=0 contra `wyd_test` (`/tmp/wyd_server_pg3.log`).
  `login_com_dsn` retornou cedo sem `WYD_E2E_CPSOCK_BIND_CANAL1/2`/PIN e não foi exercitado contra
  servidores externos; essa prova continua pendente de ambiente com PIN explícito.
- **`wyd-admin` com PostgreSQL (`--features pg`):** `RUST_TEST_THREADS=1` e
  `unset WYD_SERVER_CONTROL_URLS` → `--test sistema` **97 passed**, RC=0
  (`/tmp/wyd_admin_pg3.log`). A execução paralela falhou por `TRUNCATE` concorrente; com
  `WYD_SERVER_CONTROL_URLS` herdado do `.env`, o binário admin sobe com
  `WYD_SERVER_CONTROL_URLS invalida` e derruba os testes de processo; os 3 testes de processo
  passaram isolados depois de remover a variável. Regra registrada em `AGENTS.md` §8 e na skill
  `escrever-testes`.
- **Demais crates:** `cargo test -p wyd-core -p wyd-net -p wyd-protocol -p wyd-sim -p wyd-bots
  -p wyd-launcher -p wyd-captura --all-features --no-fail-fast --tests` → RC=0, todos os alvos
  verdes (`/tmp/wyd_other_tests2.log`). A única falha anterior era a guarda de 300 linhas em
  `crates/wyd-sim/src/dominio/combate/dano.rs` (522 linhas, pré-existente); o módulo foi dividido
  em `dano_skill.rs` (skill/mana/resistência/aparo) e `dano_golpe.rs` (dano físico/skill por
  alvo), `dano.rs` ficou com 267 linhas e os reexports de `combate/mod.rs` foram mantidos, sem
  suprimir a guarda. `wyd-sim --lib` 50 e `--test contrato` 30 verdes; `cargo clippy -p wyd-sim
  --all-targets -- -D warnings` RC=0.
- **`wyd-db` (`provision_pg`, `reversibilidade_pg`, `runner_pg`):** não rodados; exigem,
  respectivamente, cluster sem papéis, base vazia e papel `wyd_migrator` com login. Não alterei o
  cluster nem o CI; são condição de ambiente registrada (`H`).
- **Portal:** `npm --prefix wyd-portal run test:cov` → RC=0, **13 arquivos/115 testes**, linhas
  **99,08%**, statements 98,64%, ramos 93,09%, funções 99,74% (`/tmp/wyd_portal_cov2.log`);
  `make next-test-integration` RC=0 (4 passed). **E2E real** contra `wyd_test`:
  `node wyd-portal/tests/e2e/fronteira-papel.mjs` → `201 no portal, conta 1 com coin 0, INSERT
  direto recusado com 42501` (RC=0); `run.mjs` com `next dev` + `wyd-admin` real →
  `cadastro → verificação → login → logout → revogação → recuperação OK` (RC=0).
- **Python:** `uv run pytest tests/unidade tests/contrato` → 524 passed; `make py-cov` → RC=0,
  total **85%** statements e `dominio` **99%** (`/tmp/wyd_py_cov.log`).
- **Cobertura Rust focada:** `cargo llvm-cov -p wyd-server -p wyd-sim --all-features --lib
  --summary-only` → RC=0, **83,28% de linha**, 85,74% de regiões e 79,71% de funções, sobre os 620
  testes `--lib` (520 `wyd-server` + 50 `wyd-sim`); relatório sem cobertura de ramo. Esse recorte
  `--lib` não inclui os testes de integração/PG/e2e, então não substitui o piso de 85% do
  `--all-targets`; o último valor `--all-targets` do `wyd-server` segue o de §6.1 (93,32%, medido
  em 2026-12-26).

### 14.2 Correção que destravou o E2E real (`V`)

- `fronteira-papel.mjs` falhava no `POST /api/auth/register` com `ADM_INVALID_BODY` (400), enquanto
  um POST direto com o mesmo payload retornava 201. Causa: `requisitarHttp`
  (`wyd-portal/src/adaptadores/saida/http/cliente.ts`) enviava o corpo via `node:http` sem
  `Content-Length`; o servidor HTTP do `wyd-admin` lê apenas `Content-Length`, tratava o corpo
  como vazio e recusava o JSON. O cliente passou a declarar `content-length` em bytes UTF-8; o
  teste `envia content-length em bytes UTF-8 com o corpo` em `tests/unidade/gateway-http.test.ts`
  prova o cabeçalho e o conteúdo, e o `.next` do portal foi reconstruído antes do E2E.

### 14.3 Qualidade: duplicidades, redundâncias e lacunas (`V`/`P`)

- **Sem duplicidade que exija remoção:** os testes de portal se sobrepõem apenas por camada
  (unitário/contrato/integração com upstream falso/E2E Node real/UI Playwright); os testes de
  login do servidor (`login_com_dsn`, `login_do_binario`, `login_dois_canais`,
  `sessao_processo_pg`, `pin_sem_log`, `processo`) cobrem escopos distintos (DSN, binário,
  dois canais, processo/sessão, PIN em log, ciclo/processo); vida/poções/familiares têm unidade
  em `dominio/vida`, `item_de_morte`, socket em `testes_visibilidade/vida` e
  `vida_familiares`, sem caso redundante identificado.
- **Gap de E2E completo:** não existe um único caso que faça portal → launcher → cliente 7662
  real. As peças estão verdes por camada: `fronteira-papel` (portal real → `wyd-admin` real →
  PostgreSQL real, cria conta de jogo), `run.mjs` (auth real), testes do `wyd-launcher`, testes
  de login do `wyd-server`; falta o elo do cliente 7662 real. A automação Windows não teve PASS
  completo nesta rodada: a última evidência em
  `C:/Users/Canta/AppData/Local/WYD/automacoes/evidencias/captura-7662-arena-*`
  (`20261228-214757`) falhou com CLI `--client-dir compartilhado entre duas sessões`; tentativas
  anteriores falharam em PIN/em_cena/servidor e só `CAP-01` passou em `20261228-2021`. Não criar
  teste falso nem simular tela para chamar de E2E real (`P`: manter T-11).
- **PvP/morte/respawn e Arena_PvP no cliente 7662:** o teste com o cliente real não teve PASS
  completo contra o servidor de desenvolvimento e o banco `wyd`; o banco não foi alterado e não
  houve ambiente descartável. A prova de servidor para morte/respawn, vida/poções e Nyerds está
  coberta pelos testes PG acima, mas a captura 7662 permanece bloqueada (`H`/lacuna).
- **Funcionalidades ausentes ou parciais na referência:** macro/auto-ataque não existe no
  servidor/referência (lacuna registrada em `lacunas.md` §47); refino de familiares não está
  implementado (lacuna); Imp 753 e Griupan 1726 não têm IA/ataque na referência; Nyerds 769 tem
  a morte com `EF_SANC` implementada e testada. Detalhes em `lacunas.md` §47.
- **Cobertura coerente com o piso:** portal 99,08% de linha (piso 85%), Python 85% total/99%
  domínio (pisos 80%/90%), Rust default e PG verdes nas suítes executadas; a cobertura focada de
  `wyd-server`/`wyd-sim` está em §14.1. Não há job de cobertura do portal no CI e acessibilidade
  segue sem navegador/axe (T-6); `wyd-db` destrutivo e cliente 7662 seguem como lacunas.

| # | Decisão/lacuna | Opções | Recomendação (`P`) | Dono |
|---|---|---|---|---|
| T-11 | E2E completo portal→launcher→cliente 7662 e PvP Arena_PvP | A criar orquestração única com cliente real; B manter peças por camada e registrar lacuna até a captura 7662 | **B por ora**: `fronteira-papel`/`run.mjs` (portal→admin→PostgreSQL reais), launcher e servidor têm provas próprias; fechar o caso único só com captura real do cliente 7662, sem teste simulado | `wyd-client` + produto |


## 15. Rodada 2026-12-29 — GM por sussurro e equipe oficial (`V`/`P`)

- `make db-seeds-check` (`wyd-ops/scripts/ci/seeds-aceite.sh`) → `OK (modo local) — 7 consultas em
  0 e contagens estáveis na segunda execução`; sete seeds e reexecução idempotente dos quatro seeds
  de ambiente passaram com a nova equipe oficial (10 personagens: Mortal + Arch nas contas
  `admin1`..`admin5`, vagas 2/3 vazias, `teste01` sem personagens).
- `cargo test -p wyd-server --lib dominio::gm` → 4/4 verdes (parser dos comandos canônicos
  `/gm move`, `/gm goto`, `/gm set`, `/gm item`, `/gm heal`, `/gm notice`, `/gm save`).
- `cargo check -p wyd-server --all-targets` → RC 0, sem warnings; e2e `login_com_dsn.rs` adaptado
  para a conta oficial `admin1`/vaga 0 (`Aegis`) com senha por ambiente, sem PIN fixo.
- **Não executado nesta rodada (`P`/`H`):** testes de integração do handler GM em loopback/PG,
  suíte completa, cliente 7662 real; trade/party/guilda/EXP em equipe/quest em equipe/recompensas
  de level-up/Mortal→Arch/montaria continuam sem implementação (ver `wyd-server/lacunas.md` §48).


## 16. Rodada 2026-12-29 — Mortal→Arch, seeds e testes PostgreSQL (`V`/`H`)

- `make db-seeds-check` (`TMPDIR=/tmp`) → OK, 7 consultas em 0 e contagens estáveis na segunda
  execução.
- `cargo test -p wyd-core --test unidade` → 70/70 (3 de `arch`); `cargo test -p wyd-server --lib arch` → 8/8.
- `cargo test -p wyd-server --test contrato` → 21/21; `cargo test -p wyd-db --test qualidade` →
  verde, todos os módulos de produção ≤300 linhas e importações para dentro das camadas.
- `db-init` no `wyd_test` → 43 migrations aplicadas, `content_version` 9, 3 quests e 10
  `quest_step`; `cargo test -p wyd-server --features pg --test sistema arch` → 6/6
  (`arch_pg`, `arch_extra_pg` e `arch_processo_pg`, incluindo consumo de objetivos, rollback
  forçado, vaga 1 soft-deletada e concorrência na criação); `level_item_pg` → 3/3 com refino 3 e
  fallback sem refino.
- **Não executado (`H`):** captura com cliente 7662 real, provisionamento/reversibilidade em base
  vazia; GOLD de quest e refino persistido na fila seguem avaliados como `H`
  (`wyd-server/lacunas.md` §48).
