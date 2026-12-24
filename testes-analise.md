# Análise dos testes — 2026-12-23

> Pergunta: "quais testes existem, onde ficam, o que provam, o que está medido, o que falta e quais decisões continuam abertas?"
> Público: QA, donos dos sistemas e quem mantém o CI
> Dono: cada sistema para seus testes; `wyd-ops` para o padrão e o CI
> Base: `cargo test -- --list` (2026-12-23), `wyd-portal/tests/`, `.github/workflows/**`, `planejamento-0.1.0/medicao-de-cobertura-dos-oito.md`, `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md`, `planejamento-0.1.0/GAP_INVENTORY.md`
> Revisado em: 2026-12-24

**Estado:** levantamento e verificações pontuais executadas em 2026-12-23 e complementadas em 2026-12-24; sem alteração de CI e sem
novo commit/push. Marcadores: `V` = medido/visto, `H` = hipótese/leitura sem execução, `P` =
proposta. O worktree está no branch
`ops/refatoracao-completa-resolvendo-complexidades` (HEAD `e27a27a5`).

## 1. Resumo executivo

- **Rust default:** `cargo test -- --list` terminou com `RC=0` e **1.513 testes** nos 10 pacotes
  default do workspace; `wyd-launcher-ui` (Windows) tem 66 testes próprios em 3 arquivos e não
  entra no workspace Linux. Com as features PostgreSQL, somam-se **97** testes em
  `wyd-admin` (`sistema` com `--features pg`) e **20** em `wyd-server` (`sistema` com
  `--features pg`), chegando a **1.630** no total dos 11 pacotes + UI.
- **Prova pontual desta rodada:** `login_com_dsn` com a conta semeada que tem PIN passou contra
  PostgreSQL 17 descartável e dois servidores reais (`1 passed, 0 failed`), sem zerar o
  `pin_hash`; evidência em
  `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208`.
- **O que não foi medido:** a suíte completa não foi executada nesta rodada; `cargo nextest` e
  `cargo llvm-cov` não estão instalados neste host; a cobertura local mais recente documentada é
  de 2026-12-07/19; o CI não foi rodado.
- **Lacunas de teste/infra:** `wyd-protocol` e `wyd-launcher-ui` não têm entrada de cobertura no
  CI; ramo não tem passo em nenhum piso; `tests/` entra no denominador de `core`, `net` e `sim`;
  não há teste de integração/acessibilidade no portal (`tests/integracao/` e
  `tests/acessibilidade/` só têm `.gitkeep`); a falha `REC-01ERRO` da suíte de login de
  2026-12-21 continua sem correção; e este branch removeu arquivos de `wyd-ops` que os workflows
  ainda chamam (§7).

## 2. Raio-x Rust (`V`, `cargo test -- --list`, 2026-12-23)

Contagem de linhas de teste listadas por pacote/alvo; `--list` sem features extras (o padrão do
workspace). Os números incluem testes inline (`#[test]`/`#[tokio::test]`) e externos.

| Pacote | Total default | Unitários (lib/bin) | Externos por alvo |
|---|---:|---|---|
| `wyd-admin` | 178 | `src/lib.rs` 151 | `contrato` 23, `guarda` 4 |
| `wyd-bots` | 79 | `src/lib.rs` 33 | `contrato` 11, `cpsock` 12, `jogo` 5, `sistema` 18 |
| `wyd-captura` (`wyd-client/tools`) | 56 | `src/main.rs` 54 | `integracao` 2 |
| `wyd-core` | 69 | `src/lib.rs` 20 | `unidade` 49 |
| `wyd-db` | 273 | `src/lib.rs` 122 + `src/bin/wyd-db` 8 | `contrato` 17, `guarda` 2, `provision` 2, `reversibilidade` 3, `runner` 8, `sistema` 77, `unidade` 34 |
| `wyd-launcher` | 171 | `src/lib.rs` 77 | `contrato` 52, `integracao` 31, `unidade` 11 |
| `wyd-net` | 78 | `src/lib.rs` 29 | `adaptador_tokio` 17, `carga` 1, `guardas` 5, `integracao` 12, `rede` 10, `sessao` 4 |
| `wyd-protocol` | 117 | `src/lib.rs` 74 | `contrato` 34, `integracao` 6, `propriedade` 3 |
| `wyd-server` | 422 | `src/lib.rs` 353 | `contrato` 21, `controle_tls` 6, `e2e` 12, `integracao` 30 |
| `wyd-sim` | 70 | `src/lib.rs` 34 | `aplicacao` 4, `cenario` 1, `contrato` 30, `propriedade` 1 |
| **Total default** | **1.513** | | |

Features PostgreSQL (não contadas no default; listadas pelos planos e pela matriz de 2026-12-23):
`wyd-admin --features pg --test sistema` = **97** (total 275 com pg); `wyd-server --features pg
--test sistema` = **20** (total 442 com pg). `wyd-launcher-ui`: 66 testes em 3 arquivos
(`tests/estado.rs` 13, `tests/comando.rs` 50, `tests/guardas.rs` 3), sem inline, Windows-only.

Observação de contagem: o texto de `GAP_INVENTORY.md` para `wyd-protocol` ainda diz 116 testes
(73 lib + 34 contrato + 6 integração + 3 propriedade), mas a lista medida hoje traz **117**
(74 lib + os mesmos 34/6/3). O dono da linha deve atualizar quando editar o inventário; a
divergência é de documentação, não de código (`V`).

### 2.1 Onde ficam os testes por nível

- **Unitários inline:** `src/**/testes.rs`/`mod.rs` (e módulos `testes_*` em `wyd-server/cpsock`)
  mais os alvos `tests/unidade.rs` de `wyd-db` e `wyd-core`/`wyd-launcher`. Todo pacote tem lib
  unitária; `wyd-captura` testa `main.rs` inline (54) e tem `tests/integracao.rs` (2).
- **Contrato:** `tests/contrato.rs` (ou árvore `tests/contrato/`) em `admin`, `bots`, `db`,
  `launcher`, `protocol`, `server`, `sim`; `tests/guardas.rs`/`guarda.rs` em `admin`, `db`,
  `net`; `tests/contrato/guardas.rs` em `protocol` e `sim`.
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
| Unitário | `tests/unidade/guarda.test.ts`, `gateway-sessoes.test.ts`, `gateway-http.test.ts` — 3 arquivos, 25 testes (`V` documentado em 2026-12-18; `npm run test:unit` verde) | validação, papel, hash, TTL, allowlist, prazos HTTP/TLS e erros |
| Contrato | `tests/contrato/abuso-auth-portal.mjs`; roteiro `npm run test:contrato:abuso` no CI | envelope/status e abuso de auth |
| E2E Node | `tests/e2e/` com 12 scripts `.mjs` (admin, atlas, busca, fronteira-papel, home, item, mercado, noticias, personagem, planejamento, rankings, run) + `comum/setup.mjs` | F1–F11 contra `wyd-admin` real e PostgreSQL 17; fronteira `wyd_portal` com `42501`/`coin=0`/`201` |
| E2E UI | `tests/e2e/ui.spec.ts` (Playwright) e `tests/smoke/portal-admin.spec.ts` | tela → gateway → banco/admin; member recebe 403; smoke de UI |
| Integração | `tests/integracao/.gitkeep` — **nenhum teste** | alvo planejado, não executado |
| Acessibilidade | `tests/acessibilidade/.gitkeep` — **nenhum teste** | alvo planejado, não executado |
| Cobertura | `npm run test:cov` existe; **sem job de cobertura no CI** | lacuna |

O CI `portal` roda typecheck, casos de abuso, build Next.js, preparo de papéis/migrações como
`wyd_migrator`, `wyd-admin`, E2E de planejamento, E2E de fronteira e UI Playwright. O plano do
portal ainda lista `tests/integracao/` e `tests/acessibilidade/` como alvos sem arquivo; o comando
`npm run test:integration` não tem suíte correspondente.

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

### 6.1 Cobertura documentada (`medicao-de-cobertura-dos-oito.md`; `V` documento)

| Crate | Meta do plano | Piso/entrada no CI | Último valor documentado | Lacuna |
|---|---|---|---|---|
| `wyd-core` | 85% linha, 80% ramo | 85% linha (`--all-targets`) | não citado neste resumo | ramo sem passo; `tests/` no denominador |
| `wyd-net` | 85% linha, 80% ramo | 85% linha (`--all-targets`) | 91,12% linha (2026-12-18/19) | ramo sem passo; `tests/` no denominador |
| `wyd-db` | 85% | banco PostgreSQL, piso 85% | 88,28% linha (2026-12-07) | sem passo de ramo |
| `wyd-server` | 85% linha, 80% ramo | 85% linha, sem `bin`/`main`/`bootstrap` | não citado | ramo sem passo |
| `wyd-admin` | piso de ADM-09 | banco PostgreSQL, piso 85% | não citado | — |
| `wyd-protocol` | 85% linha manual, 100% opcodes | **sem entrada** (`Q7=A` decide criar com gerado fora) | não medido | D3 aberta na execução |
| `wyd-sim` | **90%** linha, 85% ramo | 85% linha (`--all-targets`) | não citado | piso 5 pontos abaixo (`D1`); `tests/` no denominador |
| `wyd-bots` | 80% linha, 75% ramo | 85% linha (`--all-targets`, sem `bin`/`main`) | não citado | piso 5 pontos acima (`D2`) |
| `wyd-launcher` | 85% linha, 85% ramo | 85% linha (sem `src/bin/`) | 92,19% linha (2574 linhas, 201 perdidas; 93,70% funções; 92,65% regiões) | ramo sem passo |
| `wyd-launcher-ui` | 70% linha | **sem entrada** (`Q8=A` decide entrada sem WebView) | 93,96% linha no recorte sem WebView (280/298); 75,47% no `src/` inteiro (320/424) | D4 aberta na execução |

`D5` (ramo sem passo em seis crates) e `D6` (`tests/` dentro da conta em core/net/sim) seguem sem
correção no CI. O portal não tem job de cobertura (`npm run test:cov` sem entrada).

### 6.2 Jobs de CI observados (`V` leitura de `ci.yml` e `_cobertura.yml`)

- `fmt` (formatação por crate/OS), `verify` (`clippy+unit` matriz), `cli` (`wyd-captura`),
  `scripts` (`node --test` do `wyd-ops`, ruff, shellcheck, prova do domínio), `coverage` (reusable
  com matriz linha + banco), `bots_carga`, `launcher_teste`/`launcher_release`,
  `pg` (matriz de banco), `dr`, `compose-db`, `gate-docs`, `audit e deny`, `portal`, mais
  `actionlint` e revisão de dependência.
- O CI usa **`cargo test`**, não `cargo nextest`. O `Makefile` ainda chama `cargo nextest` nos
  alvos `rust-test-*` e `cargo llvm-cov` nos alvos `rust-cov*`; nenhum dos dois está instalado
  neste host (`no such command`, `V`), então esses alvos não são reproduzíveis localmente.
- O `Makefile` declara `py-cov` em `.PHONY`, mas **não tem alvo `py-cov:`** definido.

### 6.3 Documentação/ops

`make doc-build` usa Zensical `--strict` (alvo local em `wyd-docs/`); o job `gate-docs` usa
`docs-check` com `uv sync --project wyd-ops --frozen`, `pytest -q` e `wyd-ops gate full`. Ver a
seguir a divergência deste branch.

## 7. Divergência crítica de infraestrutura neste branch (`V` worktree; `H` falha de CI)

O commit local `6f0c0e4b` removeu, entre outros, `wyd-ops/pyproject.toml`, `wyd-ops/tests/node/`,
`wyd-ops/scripts/ci/shellcheck.sh`, `db-prepare.sh`, `apply-series.sh`, `wyd-ops/deny.toml` e
`wyd-ops/scripts/dr/drill-backup-restore.sh`. Nenhum desses arquivos existe no HEAD atual
(`e27a27a5`), mas `ci.yml`, `docs-check` e o `Makefile` continuam a referenciá-los:

| Referência no workflow/action | Arquivo/caminho chamado | Estado no HEAD |
|---|---|---|
| job `scripts` — Testes dos scripts | `wyd-ops/tests/node/*.test.mjs` | ausente (diretório e testes) |
| job `scripts` — Ruff | `uv sync --project wyd-ops --frozen` + `uv run ... ruff` | `wyd-ops/pyproject.toml`/`uv.lock` ausentes |
| job `scripts` — shellcheck | `wyd-ops/scripts/ci/shellcheck.sh` | ausente |
| job `scripts` — prova do domínio | `wyd-ops gate prova --root .` | CLI ausente |
| `docs-check` (gate-docs) | `uv sync --project wyd-ops --frozen`, `pytest -q`, `wyd-ops gate full` | mesmo problema |
| job `analise` | `cargo deny --config wyd-ops/deny.toml ...` | `deny.toml` ausente |
| job `dr` | `wyd-ops/scripts/dr/drill-backup-restore.sh` | ausente |
| job `pg` / `portal` | `db-prepare.sh`, `apply-series.sh` | ausentes |

Esses arquivos existem em `origin/develop` (por exemplo `wyd-ops/tests/node/notificacao.test.mjs`
e `e2e-fronteira.test.mjs`), o que indica remoção nesta branch de refatoração sem atualização dos
workflows. Consequência (`H`, não executei CI): os jobs citados não podem passar neste HEAD;
localmente não é possível reproduzir `node --test`, `ruff`, `gate` nem `shellcheck` do CI. Não
alterei CI, `Makefile` ou `wyd-ops` (restrição da revisão). Decisão do dono: restaurar os arquivos
de `origin/develop` ou atualizar workflows/Makefile; até lá, `testes-analise.md` §7 e
`automacao-analise.md` §7 registram o bloqueio.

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
| T-4 | `Action.speed` (`wyd-server/lacunas.md` §41) | A manter `speed` fixo; B derivar de `attack_run` (clamp 1..6); C só medição no cliente | **decidido e implementado em 2026-12-24: B** (`dominio/velocidade.rs`, `SessoesDoCanal::attack_run_da_sessao`, log de divergência, resposta com speed efetivo; `cargo test -p wyd-server --lib` 356/356). Restam a medição §41.4 no cliente e a execução dos testes com `--features pg` | `wyd-server` + produto |
| T-5 | Arquivos `wyd-ops` removidos no branch × workflows | A restaurar de `origin/develop`; B atualizar workflows/Makefile; C manter e registrar bloqueio | **decidido em 2026-12-23: C — só registrar bloqueio agora**; não alterar CI nesta rodada | dono do branch/`wyd-ops` |
| T-6 | Suítes ausentes do portal: integração, acessibilidade, cobertura | A implementar `tests/integracao` e `tests/acessibilidade`; B declarar fora da 0.1.0; C começar por acessibilidade | A para integração e cobertura; acessibilidade antes de release público | `wyd-portal` + `wyd-ops` |
| T-7 | `Makefile` × CI (`nextest`/`llvm-cov`/`py-cov`) | A alinhar Makefile ao CI (`cargo test`); B instalar nextest/llvm-cov e usar no CI; C remover alvos mortos | A e remover/adicionar `py-cov` conforme a decisão de ferramenta; não alterar CI agora | `wyd-ops` |
| T-8 | Falha `REC-01ERRO` e limites de `testes-login` | A investigar a falha de processo; B declarar limite conhecido; C repetir a suíte completa antes de fechar | **decidido em 2026-12-23: A — investigar com log**. Investigado em 2026-12-24: a sessão `recusa-conta-001025` abriu ECAP mas o launcher não abriu `WYD` em 25 s; `Open-WydJogo` ganhou retry de clique com refoco (~7 s) dentro do mesmo teto. Falta reexecutar no cliente real (servidor local ausente); ver §11 e `automacao-analise.md` §9 | `wyd-client` (automação) |
| T-9 | Cobertura do `wyd-protocol` e `wyd-launcher-ui` no CI | A criar entradas conforme `Q7`/`Q8`; B adiar para a fase de fechamento | A quando o CI puder ser alterado; hoje `Q7`/`Q8` já decidiram A | `wyd-ops` |
| T-10 | Monitoramento/staging/segredos/alertas (`baseline-seguranca-monitoramento-deploy.md` §8) | ver documento | manter decisões recomendadas do baseline; não bloqueiam código 0.1.0 | `wyd-ops`/dono |

As demais pendências externas (`GAP_INVENTORY.md`, `A11`/`A20`/`M21`, `G-01`–`G-20`, captura A1 e
golden) não são testes que possam ser fechados nesta revisão; as decisões `P-1`–`P-8` de
`wyd/referencia-externa-2026-11.md` §9 não bloqueiam código.

## 10. Evidências e verificações desta rodada

| Evidência | Onde |
|---|---|
| E2E `login_com_dsn` com PIN (`1 passed`; logs `event=pin result=ok`; banco preservado) | `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208` |
| Interrupção Restart (`SIGINT`) + visibilidade (`SIGTERM`) + limpeza | `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\recuperacao-interrupcao-20261223-204124` |
| Recuperação isolada do relay (`relay_parado=True`, pidfile/estado removidos) | saída registrada nesta rodada e em `planejamento-0.1.0/wyd-server/lacunas.md` §44 |
| Lista de testes default (`cargo test -- --list`, `RC=0`, 1.513 testes) | comando reproduzível; saída temporária em `target/test-list-default.txt` (fora do repo; expurgo ao fim) |
| Sintaxe: `bash -n`, `py_compile`, parser PowerShell 5.1 (`PS_CHECK erros=0`) | scripts revisados em `wyd-client/automacoes/client/` |
| `cargo fmt --all -- --check` / `git diff --check` / `make doc-build` | verdes nesta rodada (`FMT_OK`, `No issues found`, 21,06 s) |
| `pre-commit run --all-files` | todos os 12 hooks `Passed` (format/lint/typecheck/build Rust e Next.js, whitespace/EOF/YAML/JSON/merge); sem supressão |
| Plano de migração Python aprovado + F1 (15 testes, cobertura 95%, ruff/mypy) | `planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md`; `wyd-client/automacoes/` |
| `Action.speed` opção B (2 testes de domínio + 3 de movimento; `cargo test -p wyd-server --lib` 356/356) | `crates/wyd-server/src/dominio/velocidade.rs`; `lacunas.md` §41.5 |
| `REC-01ERRO`: retry em `Open-WydJogo`; parser PowerShell/ASCII | `automacao-analise.md` §9; `comum/wyd-comum.ps1` |

## 11. O que não foi verificado

- A suíte Rust completa não foi executada nesta rodada (só `login_com_dsn` com PIN e a listagem);
  não há afirmação de "todos os testes verdes" neste documento.
- `cargo nextest` e `cargo llvm-cov` não existem neste host; a cobertura não foi remedida.
- `make doc-build`/CI não foram executados antes da verificação final desta rodada; os workflows
  com referências ausentes de `wyd-ops` não foram corrigidos por restrição de escopo.
- O cliente 7662 não foi reexecutado em todos os fluxos de UI após a consolidação dos scripts; a
  prova desta rodada é o exercício de interrupção/recuperação e a análise estática/sintática.
- A falha `REC-01ERRO` de 2026-12-21 foi investigada e recebeu retry em `Open-WydJogo`, mas não foi reproduzida nem reexecutada contra o cliente/servidor reais nesta rodada (o canal 1 não estava ativo e `.env` não pode ser lido); ver `automacao-analise.md` §9.
- A F1 Python foi executada (`15 passed`, cobertura 95%, ruff/mypy verdes) e o `Action.speed` B foi implementado (`cargo test -p wyd-server --lib` 356/356); restam F2–F7, a execução dos testes `--features pg` (e2e/sistema) e a medição real §41.4.
