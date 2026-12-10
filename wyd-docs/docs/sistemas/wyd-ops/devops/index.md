# DevOps — CI/CD, containers e operação local

> Pergunta: "quais workflows existem, o que cada gate prova, como rodar local e como reverter?"
> Público: Desenvolvimento, operação, arquitetura e agentes
> Dono: `wyd-ops`
> Base: `.github/workflows/*`; `Makefile`; `docker-compose*.yml`; `.github/actions/docs-check/action.yml`; ADRs `ADR-OPS-0003`–`0012`
> Revisado em: 2026-12-04

**Estado:** aceito (2026-11-26; política de dependências e de pin medida em 2026-11-27; sentinelas agendadas fechadas em 2026-11-27; job do portal medido em 2026-12-04) — F0 + F1 implementados; F2 com imagem publicada, atestados e rollback reproduzido (runtime nginx ainda pendente); F3 pendente; F4 com as duas sentinelas agendadas no ar e métricas/relatório semanal pendentes; F5 com rulesets, allowlist e ADR-OPS-0012 aplicados. Nenhum deploy de produção existe. Esta página absorveu o antigo `plano-ci-real.md`, removido em 2026-11-26; a história não é mantida em paralelo.

## 1. O que está no ar

| Workflow | Gatilho | Jobs | Check obrigatório |
|---|---|---|---|
| `ci.yml` | todo push/PR + agenda semanal (segunda, 06:00 UTC) | `fmt` (matriz 10 crates), `clippy+unit` (mesma matriz, signer em Ubuntu e Windows), `cobertura` (matriz: `wyd-db` informativa; `wyd-launcher`, `wyd-net`, `wyd-sim`, `wyd-core`, `wyd-bots` e `wyd-server` com piso de 85% de linha), `cli` (CLI de captura em Ubuntu: fmt, clippy e teste `--locked`), `scripts` (`node --test wyd-ops/tests/node/*.test.mjs`, `ruff check`/`ruff format --check` no CLI, `shellcheck` nos scripts de `wyd-ops/scripts/ci/` e `gate prova` — a prova do domínio `testes`), `gate-code`, `pg` (matriz `schema`, `reversibility`, `runner` com `postgres:17` por digest), `gate-db`, `verificar` (`gate-docs`), `analise` (audit/deny em cada crate), `portal / F1–F11` (`npm ci`, typecheck, build Next.js, `db-prepare.sh e2e`, série aplicada como `wyd_migrator`, conferência dos grants de `wyd_portal` e dois E2E em PostgreSQL 17 (`planejamento.mjs` e `make e2e-fronteira`)), `dependency-review` (PR), `workflow-lint` (actionlint), `gate-security`, `imagem-docs`, `imagem` (matriz `wyd-server`, `wyd-admin`, `wyd-portal`), `notificar resultado` | `gate-code`, `gate-db`, `gate-docs`, `gate-security`; o `portal` é job de teste, não gate de merge |
| `pages.yml` | push em `develop` + dispatch | `publicar`: `docs-check`, artefato do Pages e `deploy-pages` no ambiente `github-pages` | não (publicação, não gate) |
| `code-stable.yml` | schedule diário + dispatch | testes de `wyd-db` e `wyd-launcher` com Rust `stable`; sinal não bloqueante | não |
| `issue-status.yml` | issue aberta/rotulada/fechada/reaberta; PR aberto/ready/reaberto/sincronizado/editado/fechado; dispatch com `issue` ou `pr` | `sincronizar`: label `estado/*` + espelho no Project (exceção de `pull_request_target` escopada, ADR-OPS-0009/0012); `metadados`: `area/*` por caminho, `size/*` pelo diff e milestone herdado da issue fechada | não (automação, não gate) |
| `release.yml` | tag `v*` + dispatch | assina e publica manifesto; fecha o marco da versão | não |
| `images.yml` | schedule semanal (quarta) + dispatch | `frescor`: compara o digest pinado de cada base com o digest atual da tag via `check-image-freshness.sh`; `notificar resultado` | não (sinal agendado, não check de PR) |
| `labels.yml` | schedule semanal (segunda) + dispatch | `deriva`: compara o catálogo de `AREAS` com as labels do repositório via `wyd-ops labels drift`, só `GET`; `notificar resultado` | não (sinal agendado, não check de PR) |

Na agenda semanal do `ci.yml`, os jobs de imagem **não rodam** (`if: github.event_name != 'schedule'`): build
sem publicação não antecipa nada, e o frescor do digest pinado é do `images.yml`. `full-workflow.yml` foi
removido: era um stub com os mesmos gatilhos do CI real.

### Prova real do pacote 1A–11A (2026-11-26)

- PR [#205](https://github.com/lucascantarelli/wyd/pull/205), squash em `0c4a612`: `gate-code`, `gate-db`, `gate-docs` e `gate-security` concluíram **success** na execução real do PR; CodeQL, GitGuardian e o job de imagem de PR também passaram.
- Job de imagem (então `docs-image`, hoje `imagem-docs`) em `develop`: run [`45827609542`](https://github.com/lucascantarelli/wyd/actions/runs/45827609542), commit `0c4a612`, **success** em 50 s; **naquela publicação**, `:SHA`, `:develop` e `:latest` apontaram para `sha256:462029e…`; o manifesto de atestação contém SPDX/SBOM e provenance SLSA v1; o smoke respondeu HTTP 200.
- `code-stable`: run [`45828077654`](https://github.com/lucascantarelli/wyd/actions/runs/45828077654) (dispatch em `develop`), **success**; `wyd-db` e `wyd-ops-signer` concluíram com Rust `stable` (o `wyd-ops-signer` saiu do repositório em 2026-12-04).
- Rollback real: `make rollback TAG=f271caab…` e `TAG=0c4a612a…` puxaram imagens publicadas e responderam HTTP 200, sem build da árvore; digests `sha256:f789081…` e `sha256:462029e…`.
- Os logs dos runs recentes dos então `code`, `docs`, `docs-image`, `security` e `ci-db` (hoje os jobs de `ci.yml`) e do `code-stable` não contêm o aviso de Node 20 nem a SHA `ea165f8…`.

### Por que os gates não têm filtro de caminho

Os gates moram num arquivo só — `.github/workflows/ci.yml` — e nenhum usa `paths:`. Um check obrigatório filtrado por caminho fica em **Expected** em PR que não toca aquele caminho e bloqueia o merge para sempre. Por isso todo job de gate do `ci.yml` roda em todo PR; o custo é baixo em repositório público e o bloqueio eterno é pior. Os quatro agregadores estão aplicados nos rulesets de `develop` e `main` desde 2026-11-26; `strict` é `false` em `develop` e `true` em `main`.

## 2. O que cada gate prova

- **`gate-code`**: formatação, lint `-D warnings`, testes unitários dos três crates e os contratos públicos de `migrate`/`provision` (`wyd-db --test contrato_api_migrate --test contrato_api_provision`), mais a suíte dos scripts Node (`node --test wyd-ops/tests/node/*.test.mjs`, que reprova job deste workflow sem domínio), o job `cli` da captura e o `ruff check`/`ruff format --check` do CLI Python no job `scripts` (regras em `wyd-ops/pyproject.toml`, largura 110); os três crates são portáveis — o núcleo do `wyd-launcher` é Rust puro, sem Tauri nem `cfg(windows)` —, e só o empacotamento NSIS futuro do launcher exigirá `windows-latest`. Cobertura é bloqueante em `wyd-db` pelo check `cobertura / wyd-db (PostgreSQL)` do reusable `_cobertura.yml` (PostgreSQL 17, todos os alvos por estado de banco, piso de 85% de linha sobre o código de produção de `crates/wyd-db/src` — `bin/` e `tests/` fora da conta —; medido 88,28% — 2320 de 2628 — em 2026-12-07) e em `wyd-launcher`, `wyd-net`, `wyd-sim`, `wyd-core`, `wyd-bots` e `wyd-server` pelo mesmo piso de 85% de linha; cada crate sobe `coverage-summary.txt` + `lcov.info` por 7 dias.
- **`gate-db`**: os três alvos PostgreSQL. `schema` aplica a série e roda `sistema_pg`; `reversibility` prova `up → down → up`; `runner` prova a porta `PgAdapter` e o advisory lock com `wyd_migrator` LOGIN.
- **`gate-docs`**: `make gate` — o composite `docs-check` roda primeiro os testes unitários dos verificadores (`uv run --frozen pytest -q`) e depois o CLI `wyd-ops gate full` (skills, evidência de lacunas, montagem, build MkDocs, links/âncoras/navegação, contagens, testes e censos). A saída é um resumo por domínio; `--json` é o contrato do agente (ADR-OPS-0010).
- **`gate-security`**: `cargo audit` e `cargo deny` em cada crate; `npm audit --omit=dev --audit-level=high` no lockfile do `wyd-portal` (o audit completo roda informativo); `pinos` roda o domínio `pinos` do gate — action sem SHA de 40 hex, imagem de terceiro sem `@sha256:` ou a mesma imagem com digests diferentes entre workflow e Compose reprova; em PR, `dependency-review` falha em severidade `high`; `workflow-lint` roda actionlint 1.7.12 em imagem por digest.
- **`portal / F1–F11`**: o único job que executa o portal. Sobe PostgreSQL 17, roda `npm ci`, `npm run typecheck`, `npm run build`, cria os papéis com `db-prepare.sh e2e` (que já libera `LOGIN` de `wyd_migrator`, `wyd_portal` e `wyd_admin` no banco descartável), aplica a série com `apply-series.sh` como `wyd_migrator`, confere os grants de `wyd_portal` num bloco `DO` com `has_schema_privilege`/`has_table_privilege` (`INSERT` em `portal.person`, sem `USAGE` em `game`) e roda o E2E `tests/e2e/planejamento.mjs` e o `make e2e-fronteira` (portal e `wyd-admin` reais). O build do Next.js tem 18 páginas estáticas e 27 rotas; o E2E `planejamento.mjs` usa TOTP real e um servidor HTTP falso no lugar do `wyd-admin`, e o `make e2e-fronteira` usa o binário real do `wyd-admin`. O job entra no agregado `gate-security` (o `gate-security` depende de `analise`, `portal`, `dependency-review` e `workflow-lint`).

### Armadilhas medidas do job do portal (2026-12-04; grant de papel medido em 2026-12-07)

1. **Papéis antes das migrations.** A série referencia `wyd_owner`; sem os papéis de `db-prepare.sh`, o job para no primeiro arquivo com `role "wyd_owner" does not exist` (exit 3).
2. **Domínio no relatório.** O job precisa de prefixo em `DOMINIOS` do relatório do Slack; sem `portal /`, o `testes / wyd-ops` reprova o job como “sem domínio”.
3. **Smoke da imagem com banco.** A home consulta o Postgres; o smoke de `/` sem DSN morre com “variável de ambiente ausente: DATABASE_URL”. O smoke usa `/api/health` com `DATABASE_URL`/`SESSION_SECRET` e `--add-host=host.docker.internal:host-gateway`.
4. **Série como superusuário não concede ao portal.** `0001` usa `ALTER DEFAULT PRIVILEGES FOR ROLE wyd_migrator`; aplicada como `postgres`, o `wyd_portal` fica sem `INSERT` em `portal` e o cadastro morre em `42501` (medido em 2026-12-07). O job aplica a série como `wyd_migrator`.
- CodeQL continua em **default setup** do GitHub (actions, JS/TS, Python, Rust); não há workflow CodeQL duplicado.

### Contrato de Node do job `scripts` (medido em 2026-11-28)

O job `scripts` não fixa versão: usa o Node da imagem do runner, **24.22.3** em `ubuntu-26.04`
(build `20261122.9`). Foi isso que derrubou o job do PR #243 — em 24.22.3 `node --test <diretório>`
trata o diretório como arquivo de teste e falha com `Cannot find module .../wyd-ops/tests/node` sem
rodar a suíte inteira — **44** casos em 2026-11-28 —, enquanto 20.20.2 e 26.13.0 aceitam a mesma forma. A invocação passou a ser **por
arquivo, com o glob expandido pelo shell** (`node --test wyd-ops/tests/node/*.test.mjs`), que rodou
44/44 em 20.20.2, 24.22.3 e 26.13.0 e roda **35/35** no Node 26.13.0 medido em 2026-11-30, depois da
migração do `sync-issue-status.test.mjs` para `pytest`. O glob entre aspas — o do próprio Node — não serve de contrato:
passa em 24 e 26 e falha em 20.20.2 com `Could not find '...*.test.mjs'`. O contrato é o **Node 24 LTS
do `ubuntu-latest`**: a suíte não usa nada além de `node:test` e nenhum job instala Node por action.

### Domínio `workflows` do gate (2026-11-29)

O `gate-docs` lê `.github/workflows/*.yml` no domínio `workflows`: mede o diretório — nome de cada
arquivo, id de cada job e o `name:` exibido, sem expressão de matriz — e confere contra ele toda citação
da documentação (`planejamento-0.1.0/`, `AGENTS.md` e `README.md`). Arquivo (`.github/workflows/<nome>`) e
job agregador (`gate-*` citado como job, check ou ruleset) que não existem reprovam com `arquivo:linha`.
Nome solto de arquivo que existe no diretório conta em qualquer frase (`o job `cobertura` do `ci.yml``),
sem exigir a palavra `workflow`; nome que já saiu dele (`code.yml`, `full-workflow.yml`) entra quando a
frase o trata como história (`então`, `antigo`, `removido`, `não existe`, `deixa de existir`) e a mesma
marca o isenta; dali em diante vale o contexto — a frase chamar de workflow ou continuar enumeração
aberta. Ficam fora os YAML que não são workflow: os que resolvem para outro arquivo do repositório
(`docker-compose*.yml`, `dependabot.yml`, os formulários de `.github/ISSUE_TEMPLATE/`,
`.pre-commit-config.yaml`) e os que não têm arquivo versionado e são de outra natureza (`mkdocs.yml`,
`compose.yaml`). A medição de 2026-11-29, refeita nesta data em duas execuções (`gate fast` e
`gate check workflows`), fecha em **6** workflows, **26** jobs, **211** citações de arquivo e **61** de
job conferidas e **29** isentas por marca de registro (`então`, `removido`, `não existe`) ou por data na
frase/seção — cada isenção sai em `--details`. Os números anteriores desta subseção (**217** citações de
arquivo e **27** isentas) não se reproduzem na árvore atual e ficam substituídos por esta medição. Na
passagem em que a ampliação de contexto entrou, ela recuperou **105** citações de arquivo existente e
**14** de workflow removido que a regra anterior descartava por a frase não trazer a palavra
`workflow`. O domínio não valida YAML: quem reprova sintaxe
é o `actionlint` do `workflow-lint`.

Desde 2026-11-29 o domínio também confere o **default da toolchain**: cada `inputs.toolchain.default`
de `.github/actions/*/action.yml` tem de ser igual ao `channel` de `rust-toolchain.toml`. A checagem
nasceu de uma divergência real — `setup-rust` em `1.100.0` e o arquivo em `1.100.1`, o que fazia o CI
instalar uma toolchain e baixar outra. Divergência reprova com `arquivo:linha`, e action que não declara
esse input fica fora da contagem; no `gate fast` de 2026-11-29 são **2** defaults conferidos
(`setup-rust` e `testes-rust`), ambos em `1.100.1`.

### Citação de caminho em `SKILL.md` no domínio `skills` (2026-11-29)

O domínio `skills` também confere que todo caminho de arquivo citado em crase num `SKILL.md` existe no
disco (`wyd-ops/src/wyd_ops/gate/checks/skills.py`, `caminhos_citados`): caminho inexistente em skill é orientação
podre, porque o agente lê a skill e procura arquivo que não está lá. Medição de 2026-11-30: **48**
citações de caminho conferidas em **32** arquivos de IA, nenhum problema (eram **46** antes da
normalização dos seis caminhos ambíguos em 2026-11-30, **42** antes de `executar-issue` passar a
citar o roteador, e **43** antes de os 12 nomes homônimos dos `SKILL.md` ganharem pasta ou
placeholder explícito). O **nome solto** — arquivo citado em crase sem barra, como
`plano-migrations.md` — passou a ser medido no mesmo dia, fechando a forma que `OPS-06` declarava em
aberto (`nomes_soltos`): **44** citações resolvidas, **11** homônimas e **4** ausentes declaradas fora
da medida, nenhum problema (eram **45** antes da normalização de 2026-11-30; a citação do arquivo da
toolchain em `revisar-infra` entrou em 2026-11-29). O nome é resolvido no índice por arquivo da árvore; **sem nenhum arquivo
com aquele nome, reprova** — é assim que página renomeada vira erro, em vez de ponteiro morto na prosa.

A medida vale para **AGENTS.md e as páginas de `.agents/skills/`**, não só para `SKILL.md`: é o mesmo
agente lendo o mesmo tipo de instrução. Duas ausências legítimas, contadas e não reprovadas: **homônimo**
(`lacunas.md`, `SKILL.md`, `Cargo.toml`), que não tem alvo único sem contexto, e **ausência declarada no
próprio item** — o trecho diz `não existe`, `planejado` ou `removido`, como em `mkdocs.yml` e
`full-workflow.yml` no `AGENTS.md` §9. Nome ausente sem essa marca reprova, e a mensagem pede que o
aviso seja escrito: citar arquivo que não existe é aceitável; citar sem dizer que não existe, não.

Entra na medida a crase cujo conteúdo tem cara de caminho — duas ou mais partes separadas por `/`, com
letra, número, `_`, `-` e `.` — e cujo primeiro segmento é uma pasta de topo do repositório
(`.agents/`, `planejamento-0.1.0/`, `crates/`, `wyd-docs/`…); o caminho é conferido como
`raiz/<citado>` e a falha sai em `arquivo:linha`. Skill que cita caminho morto mente para o agente.

Ficam fora da medida, e por isso não reprovam nem contam:

- **nome sem crase** e **nome sem extensão** (`Makefile`), que não se resolvem por nome de arquivo;
- **nome solto com extensão que não é de arquivo do repositório** (`.bin`, `.lock`), como payload do
  cliente e trava de runtime, e **nome homônimo**, contado no resumo;
- **pasta** (termina em `/`), mesmo que ainda não exista: o planejamento prevê pasta antes de criá-la;
- **placeholder** (`<crate>`, `NNNN_slug`, `*`, `...`), que não é caminho real;
- **caminho relativo à pasta do sistema** (`docs/convencoes.md`), que não tem raiz única no repositório
  — só entra quando o primeiro segmento é pasta de topo;
- crase que não é só caminho (`arquivo.md §3`, com espaço) e **caminho absoluto de máquina** (`C:\…`),
  que não são caminho relativo do repositório;
- citação **fora de `SKILL.md`**: `AGENTS.md`, `README.md`, o roteador `.agents/skills/README.md` e os
  demais `.md` das pastas de skill o domínio não lê.

**Seis formas ficam fora de escopo, por decisão de 2026-11-29 registrada em `OPS-06`**
(``lacunas.md`` (`planejamento-0.1.0/wyd-ops/docs/lacunas.md`) §2), cada uma por um motivo que o arquivo não resolve:

- **pasta** (`crates/`): o planejamento prevê pasta antes de existir, então não há arquivo para conferir;
- **placeholder** (`NNNN_slug`, `<crate>`): é molde de nome, não caminho;
- **caminho relativo à pasta do sistema** (`docs/convencoes.md`): não tem raiz única no repositório, e
  resolver contra a pasta de cada skill seria inventar o contexto;
- **caminho absoluto de máquina** (`C:\…`): varia por máquina e não promete arquivo no repositório;
- **nome sem crase**: sem a marca, o mesmo texto é prosa comum, e a extração viraria adivinhação;
- **nome sem extensão** (`Makefile`): palavra comum, sem marca que o distinga de vocabulário técnico.

As duas formas que continuam **medidas** são caminho com barra ancorado em pasta de topo e nome solto
com extensão de arquivo do repositório — a lacuna não deixa ponta aberta, deixa escopo declarado.

### Caminho citado em página e no planejamento no domínio `caminhos` (2026-11-30)

O `skills` confere caminho em crase dentro de `SKILL.md`; as páginas publicadas, o planejamento e o
`AGENTS.md` citavam caminho sem essa conferência. A medição de 2026-11-29 achou **39** resíduos:
**18** caminhos mortos (17 no planejamento, 1 em ADR publicado) e **21** `crates/**` que o texto dava
como existentes. O domínio `caminhos` (`wyd-ops/src/wyd_ops/gate/checks/caminhos.py`) fecha a forma:
citação em crase com cara de caminho, resolvida na árvore real por quatro raízes — raiz do
repositório, `planejamento-0.1.0/`, `wyd-docs/` e `wyd-docs/docs/sistemas/<sistema>/`. Caminho
ausente só passa com **ausência declarada** no próprio trecho (`planejado`, `previsto`, `não existe`,
`removido`, `ausente`) ou com **data** anterior à medição do censo, na frase ou na seção; as duas
saem em `--details` com o motivo. Não há isenção por prefixo: `crates/**` planejado precisa do texto.
Árvore que o git ignora (`target/`, `deprecated/`, `wyd-client/files/`, `site/`) fica fora da medida,
para o veredito não depender de quem buildou. Medição de 2026-11-30 (check isolado, no container do
CI): **1.644**
citações — 503 publicadas, 1.108 no planejamento e 33 no `AGENTS.md` —, **1.587** resolvidas,
**40** declaradas ausentes/planejadas, **17** isentas por data, **0** reprovadas. Na adoção o domínio
rodou em aviso (`WYD_GATE_AVISO=caminhos`, que reporta o problema sem derrubar o gate); com o backlog
corrigido, passou a **bloquear** no `gate fast` e no `gate full`.

### Contagem de testes no domínio `testes` (2026-11-30)

A contagem de casos era copiada à mão em cinco páginas e divergia sem aviso. O domínio
(`wyd-ops/src/wyd_ops/gate/checks/testes.py`) mede `wyd-ops/tests/test_*.py` por AST e
`tests/node/*.test.mjs` por `^test(`, confere as citações dos cinco documentos e exige a quebra por
arquivo em `plano-de-testes.md`, a dona do número. A medição é estática porque `pytest --collect-only`
custa ~3 s, um quarto do `gate fast`; a igualdade com o coletor real é provada por
`wyd-ops/tests/gate/checks/test_testes.py`, que roda o coletor e compara com a contagem estática. O alvo
`make prova-testes` (`wyd-ops gate prova`) soma um a cada citação real, exige que o domínio reprove
nomeando arquivo, citado e medido, e devolve o arquivo ao original. A prova roda no job `scripts` do
`ci.yml` desde 2026-11-30, depois do Ruff e com o mesmo `uv run --frozen`: antes só existia à mão e podia
envelhecer sem ninguém notar. O custo medido no host é de 11,7–13,5 s (três execuções em 2026-11-30),
dentro do teto de 5 min do job; os números vêm de
`testes.CITACOES` e de `testes.medir`, nunca digitados no script. A perturbação lê o texto **cru**
(`read_bytes`, sem tradução de newline) porque são esses os offsets que a conferência fatia: em arquivo
CRLF, `read_text` encolhe o índice a cada linha já lida e a prova passaria a alterar outro trecho —
desalinhamento que não aparece na árvore do repositório (LF) e que o teste cobre com um arquivo CRLF
de propósito.

### Política de pin no domínio `pinos` (2026-11-30)

Até 2026-11-30 a regra de pin era um script de CI, que rodava só no job `pinos`, depois do push. Ela
virou domínio do gate (`wyd-ops/src/wyd_ops/gate/checks/pinos.py`): o `make gate-fast` reprova action
sem SHA de 40 hex e imagem de terceiro sem `@sha256:` antes do commit e o script foi apagado — não há
dois donos da regra. O job próprio também saiu: o `gate-docs` roda `gate full`, que já inclui o
domínio, e o CI deixou de instalar Python duas vezes para a mesma checagem.

O que entra na medida, sem rede e sem `git`: todo `uses:` de `.github/`, com a action local
(`./.github/actions/...`) fora; todo `FROM` de `*Dockerfile`; todo `image:` de `docker-compose*.yml` e
do workflow (o `services: <nome>: image:` do CI); e a linha de `docker run`/`docker pull` do workflow
que traz imagem.

Desde 2026-12-07 o domínio também compara o digest entre os dois lados: a mesma imagem (repositório,
sem tag nem digest) com dois digests diferentes em `.github/workflows/` e no Compose reprova, e a
mensagem nomeia os dois usos. Foi o desvio real — Compose em `postgres:19-alpine`, CI em
`postgres:17` — que pôs o binário novo sobre o `PGDATA` antigo e derrubou o cluster. O `services:
<nome>: image:` do workflow passou a ser lido nessa mesma passagem: antes o `postgres:17` do CI era
invisível para o domínio. `FROM` de Dockerfile fica fora da comparação, porque estágios de build usam
majors diferentes do mesmo repositório de propósito. Ficam fora a imagem deste
repositório (`wyd/<nome>` e `ghcr.io/<dono>/wyd-docs`, cuja tag é contrato de publicação) e o alias de
estágio (`FROM build`). Frescor de digest continua em `images.yml`: depende de rede e de
`docker buildx`, e o gate de PR é offline de propósito.

Medição de 2026-11-30, no `gate fast` com a árvore desta entrega: 65 referências de action e 18 de
imagem, nenhuma reprovada; na árvore de então, o script anterior devolvia o mesmo conjunto e saía 0. A falha lista `arquivo:linha` e o motivo (`action
sem SHA de 40 hex` ou `imagem sem digest`), então a correção aponta a linha exata.

### Tabela dos carregadores no domínio `skills` (2026-11-29)

A alternativa B de `Q-SKILL-1` classificou as skills de disco fora da lista fechada como **recurso
interno**, cada uma com carregador nomeado, e a tabela `Skill | Carregador nomeado` da §2.1 de
``verificacao-de-skills-e-integracoes.md`` (`planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md`) é a dona
da classificação. O domínio confere essa tabela contra o disco em três direções
(`wyd-ops/src/wyd_ops/gate/checks/skills.py`, `recursos_internos`): nome classificado que não existe em
`.agents/skills/` reprova; skill de disco fora da lista fechada e ausente da tabela reprova; linha
sem carregador nomeado — ou com carregador que não é skill, nem de disco nem da lista fechada —
reprova. A quarta direção é a que fecha o silêncio: **o carregador tem de citar a skill que carrega**,
por nome ou apontando o roteador `.agents/skills/README.md`; carregador que não nomeia a skill é
promessa, não caminho. Medição de 2026-11-29: **23** recursos internos conferidos com carregador
citado, nenhum problema (os 18 pares sem citação foram corrigidos no mesmo dia), e o resumo do
domínio imprime essa contagem.

A regra não se cala por ausência do lado que ela confere: **página ausente reprova** (sem ela a
classificação fica sem dono e a tabela não tem como ser conferida), e página presente sem a §2.1 ou
sem a tabela `Skill | Carregador nomeado` também reprova. A **pasta `.agents/skills/` ausente não
desliga nada**: o disco é lido como vazio e cada nome da tabela reprova por inexistente; só passa
sem a pasta quem tem a tabela vazia — repositório sem skill de projeto, que não é o caso daqui.
Ampliar a lista fechada (alternativa A) continua compatível, registrada em §2.1 da mesma página.

### Catálogo do roteador no domínio `skills` (2026-11-29)

O contrato do `.agents/skills/README.md` exige que a pasta de skill nova entre no roteador no mesmo
commit, e até 2026-11-29 nada conferia: a exigência era promessa, e uma skill nova podia entrar no
disco sem estar no catálogo que o agente lê antes de escolher. O domínio passou a conferir
(`wyd-ops/src/wyd_ops/gate/checks/skills.py`, `roteador`): toda skill em disco tem linha no roteador, toda linha
aponta o `SKILL.md` da skill que nomeia e nenhum link é órfão. Três reprovações: skill em disco sem
linha; linha apontando arquivo inexistente; linha que leva a outra skill (o destino é a pasta de outro
nome). Roteador ausente também reprova — sem catálogo a exigência não tem como ser conferida.

Medição de 2026-11-29: **30** skills em disco e **30** linhas no roteador, nenhuma divergência nos dois
sentidos; o resumo do domínio passou a imprimir `30 skill(s) no roteador`.

### Domínio `provas` do gate (2026-12-02)

As tabelas `Critério | Norma dona | Prova` das skills de revisão e de escrita são contrato medido, não
prosa. O domínio `provas` exige um marcador `<!-- prova-por-item: <eixo> -->` antes de cada tabela,
confere que o eixo tem dono único (a revisão aponta para o eixo dono em vez de copiar a tabela), resolve
cada `§` contra os títulos reais do arquivo citado e valida a prova como caminho existente, alvo do
`Makefile`, subcomando `cargo`, `pytest`/`node --test`/`npm run` com alvo real ou `LAC-SKILL-*`
declarada. Caminho movido, âncora renomeada, `make` inexistente e placeholder reprovam na linha.

```bash
uv run --project wyd-ops wyd-ops gate check provas --root .
```

A contagem de linhas e eixos sai no resumo do gate; não se copia número para página.

## 3. Como rodar local

```bash
make gate        # mesmo gate do CI, dentro da imagem :gate (testes + gate full)
make gate-check DOMINIO=rotulos  # um domínio só, no mesmo container, com --details
make gate-fast   # checks nativos (layout, alvos, caminhos, capacidades, skills, lacunas, contagens, testes, censos, hoje, workflows, pinos, rotulos), sem Docker/MkDocs
make test-gate   # atalho isolado para os testes de fixture dos verificadores
make prova-testes # prova de fogo do domínio "testes": perturba cada citação e exige reprovação
make fmt         # cargo fmt --check nos três crates
make lint        # cargo clippy -D warnings nos três crates
make test        # testes unitários (wyd-db --lib + contratos de migrate/provision; signer e launcher --locked)

make docs-up     # puxa a imagem publicada e sobe com --no-build em 127.0.0.1:8000
make docs        # constrói da árvore de trabalho (dev, tag :dev)
make docs-down   # para o site

make db-up       # PostgreSQL 17 local em 127.0.0.1:5432, tmpfs
make db-init     # papéis com senha `test`, série como wyd_migrator e seed DEV-ONLY
make db-down     # para e descarta o banco local
make rollback TAG=<sha>   # puxa a tag e sobe com --no-build, sem construir a árvore
```

### Nomes de serviço: comparação antes/depois (2026-12-03)

A comparação foi lida em `deprecated/docker-compose*.yml`, `deprecated/Makefile` e
`deprecated/docs/rust/{05-stack-docker,10-devops-ci}.md`, confrontados com os três Compose atuais,
o `Makefile` e os scripts de CI. O legado é referência de comportamento, não fonte de nome: a regra
final é **um nome por papel**, sem alias e sem serviço que só exista para preservar o passado.

| Item | `deprecated/` (antes) | Atual (final) | Decisão e motivo |
|---|---|---|---|
| Site | `mkdocs` | `docs` | Nome por papel, não por ferramenta. O gerador continua sendo MkDocs; o serviço e a imagem publicada são `docs`. Não existe serviço nem alias `mkdocs`. |
| Plano de controle HTTP/JSON | `gateway` | `gateway` | Mantido: é o mesmo papel e o DNS interno `gateway:7600`. O binário e a imagem continuam `wyd-admin`; nome de binário não é nome de serviço. |
| Canais de jogo | `server-canal-1`, `server-canal-2` | `server-canal-1`, `server-canal-2` | Mantidos: um processo por canal, mesma imagem e bind próprio. |
| Portal | `portal` | `portal` | Mantido. |
| Banco de desenvolvimento | `db` | `db` | Mantido. O schema deixou de ser aplicado no boot dos canais e passou ao one-shot `db-init`. |
| Bootstrap do banco | migrations no boot de `gateway`/canais | `db-init` | Serviço **novo por papel**, não renomeação: roda uma vez, depende de `db` saudável e encerra com 0. |
| Banco de teste | não existia; testes usavam o `db` | `db-test` | Serviço **novo por papel**, perfil `test`: `tmpfs`, porta `55432` em loopback e sem volume. Isola o teste do banco de desenvolvimento; não é variante do `db`. |
| Gate de documentação | rodava por `make`/CI, sem serviço | `gate` | Serviço **novo por papel**, perfil `gate`, que executa o mesmo gate do CI. Não sobe em `up` comum. |
| Observabilidade | `prometheus`, `alertmanager`, `alert-sink`, `blackbox-exporter`, `grafana`, `loki`, `alloy`, `node-exporter` | não migrada nesta entrega | Não foi inventado substituto. A ausência é escopo atual, não promessa de nome futuro; quando entrar, entra por papel e com dono. |
| Volume do banco | `wyd-pgdata` fixo | `pgdata` no projeto `wyd` → `wyd_pgdata` | Nome derivado do projeto Compose. Evita colisão entre stacks e permite `-p`/stack paralela; não fixar `name:` é o padrão mais eficiente. |
| Rede | `wyd` fixa | rede declarada `wyd` no base → `wyd_wyd` | Mesmo motivo do volume: o nome deriva do projeto; a rede explícita deixa o monitoramento alcançar `server-canal-1:9898` sem depender da rede default. |
| Subir/derrubar | `docker compose up -d --build` e `down`; `stack-up`/`stack-down` sem perfil; produção por overlays | `make docs-up` para o site publicado, `make db-up` para o banco, `make db-test` para o teste e `make stack-up`/`make stack-down` para a stack com `--profile stack` | Separa o caminho padrão (imagem publicada), o banco, o teste descartável e a stack opt-in. O `Makefile` é fachada; não duplica a definição do Compose. |
| Chave de bind do gateway | `WYD_ADMIN_BIND` / `WYD_ADMIN_PORT` | `WYD_GATEWAY_BIND` / `WYD_GATEWAY_PORT` | A chave de topologia segue o nome do serviço. `WYD_ADMIN_SERVICE_TOKEN` e `WYD_DB_URL_ADMIN` permanecem: são contrato do papel administrativo e DSN do banco, não nome de serviço. |
| `version:` e `container_name` | ausentes | ausentes | Nenhum Compose usa chave depreciada nem nome de container fixo; o Compose não emite aviso. |

Regra aplicada: `docs` é o único nome do serviço de documentação; `gateway` é o único nome do plano
de controle; `db`, `db-init` e `db-test` são papéis distintos do PostgreSQL; `gate` é ferramenta de
verificação. Nenhum desses nomes é alias de outro, e todos os `depends_on`, healthchecks, portas,
scripts, `Makefile` e páginas usam essa lista.

**Por que o `rotulos` mede 9 pastas nos dois lados.** O domínio mede a árvore que existe sob `--root`, e
`deprecated/` fica fora dela: é legado local que o `.dockerignore` também exclui do contexto da imagem.
Por isso ele está em `IGNORAR` (junto de `.git`, `target`), não em `SEM_AREA` — isenção é para pasta que
a árvore tem e a regra dispensa. Assim, `make gate-fast` no host e `make gate-check DOMINIO=rotulos` no
container imprimem o mesmo resumo: `9 de 9 pasta(s) de topo e 10 de 10 crate(s) cobertos; 2 pasta(s) e
0 crate(s) isentos` — `.agents` e `.vscode` são as duas isenções.

Depuração por linha de comando (sem UI), com o mesmo alvo das configs de `.vscode/`:
[`depuracao-local.md`](depuracao-local.md) — evidência executada em 2026-11-26, breakpoint atingido em
`wyd-server` e `wyd-admin`.

O gate local usa a imagem `:gate` construída da árvore (`pull_policy: build`); o CI usa `setup-python` + o composite `docs-check`. A ordem dos verificadores é a mesma nos dois, e os testes unitários rodam antes do `gate full`. O teste paralelo-vs-sequencial é executado no Linux e no macOS, onde `fork` existe; o **skip é apenas do Windows**, porque não há `fork` lá. A imagem copia a árvore de evidência no build e roda `/app` **sem bind mount**, que é a condição da medição controlada abaixo; as duas últimas execuções após as edições de 2026-11-26 ficaram em **24,2–27,0s** (494 páginas); a medição controlada de 480 páginas permanece **20,5–21,5s**. Medições com bind mount pertencem a outra condição e não são repetidas aqui. Cliente e legado continuam fora do contexto por `.dockerignore`.

### Medição do gate completo e do check de links (2026-11-26)

Ambiente: Docker Desktop 29.9.3, imagem `python:3.15-slim` (Python 3.15.2), 8 CPUs e 16 GB, host Windows; `MSYS_NO_PATHCONV=1` no Git Bash para preservar `/app`. A mesma árvore de 480 páginas e os mesmos argumentos foram usados nos dois lados: a imagem construída de um worktree de `f271caa` (`git worktree add .gate-antes f271caa`, removido após a medição) e a árvore de trabalho. A partir da raiz:

```bash
docker build -f wyd-ops/wyd-docs.Dockerfile --target gate -t wyd-gate-antes:local .
docker run --rm wyd-gate-antes:local python -m gate full --root /app --json
docker run --rm wyd-gate-antes:local bash -c "python preparar.py && mkdocs build --dir .build/docs --output site && python -m gate check links --root /app --json"
```

Para o lado atual, os mesmos comandos com a tag `wyd-gate-depois:local`, construída da árvore de trabalho. Cada lado foi executado duas vezes; a tabela registra as duas medições, não uma estimativa.

| Medição | Antes (f271caa) | Depois (árvore atual) | Fração de `links` no gate |
|---|---|---|---|
| Gate completo | 35,9s e 40,1s | 21,5s e 20,5s | — |
| `links` dentro do gate completo | 25,0s e 28,0s | 9,4s e 8,6s | 69,6%/69,9% → 43,5%/41,9% |
| `links` isolado | 23,9s e 27,8s | 8,8s e 8,1s | — |

Estado, resumo e lista de problemas são idênticos nas oito execuções: PASS, `480 páginas, 478 fontes`, zero problemas. O `build` (9,5–10,1s depois) passou a ser o maior domínio; `links` deixou de dominar o total. A primeira etapa (índice do site em memória, hash por string normalizada e limpeza única de code span) levou o gate a 25,2–29,4s e `links` a 11,9–16,0s; a segunda (parse HTML em processos com `fork` explícito, sem reimportar o módulo principal) fechou em 20,5–21,5s. O parse sequencial de 480 páginas leva 10,9s no container e 5,6s com 8 processos.

A medição de ~43s citada antes desta revisão não pôde ser reproduzida: não há comando ou condição de ambiente registrados, e a própria imagem pré-otimização mede 25,0–28,0s de `links` e 35,9–40,1s de gate completo nesta condição. Este documento registra apenas as medições acima.

O ciclo curto é nativo e não depende de Docker/MkDocs porque o `mkdocs==2.0.dev6` usa `PosixPath` e não roda no Windows. O caminho completo é o do CI/container.

### Partida por worker, fases e paralelismo (2026-11-30)

Condição: host Windows, 8 CPUs reportados, Docker Desktop aberto, árvore de 277 páginas; mediana de três
execuções, salvo onde a coluna diz outra contagem. Cada linha tem o valor medido e o comando que o
produziu — nada aqui é estimativa.

| Medida | Valor | Comando |
|---|---|---|
| partida de um worker | **0,67–1,00 s** (mediana 0,88 s); `python -c pass` 0,061 s e `import wyd_ops.gate.registry` 0,313 s | `python -m wyd_ops.gate.worker <domínio> --root <árvore vazia>`, um domínio por vez, 3× |
| `lacunas`, total | **5,75–6,77 s** (mediana 6,46 s) | `wyd-ops gate check lacunas --root .` |
| `lacunas` · `_confere_somas` | **2,39 s** | instrumentação de `verificar` com `functools.wraps`, 3× |
| `lacunas` · `_confere_citacoes_wyd_db` | **2,49 s** | idem |
| `lacunas` · `_conferir_bloqueios_decisoes` | **0,24 s** | idem |
| `lacunas` · `_confere_status` | **0,003 s** | idem |
| `lacunas` · varredura dos registros, placar e ledger (resto) | **≈1,3 s** | diferença entre o total e as quatro fases |
| `links` com HTMLParser | **5,73–7,21 s** (mediana 7,21 s) em 277 páginas; primeira corrida fria 23,06 s; `--jobs 1` 7,54 s | `wyd-ops gate check links --root . --json` |
| cache compartilhado do `Workspace` | **1,5%** — 16,38 s com cache quente contra 16,64 s com cache novo e SO quente (18,52 s na primeira) | `executar_sincrono` três vezes em processo, duas com o mesmo `Workspace` |
| paralelismo no host | **1,03×** — 13,42 s com `--jobs 1` contra 12,98 s com `--jobs 4`; `--jobs 8` 12,51 s (1,26×) | `wyd-ops gate fast --root . --jobs N --json`, quatro pares alternados 1×4 |
| paralelismo no container | **≈1,0×** — gate de 10,30 s e 8,88 s com `--jobs 1` contra 11,34 s e 9,24 s com `--jobs 4` | `docker compose --profile gate run --rm gate bash -lc "uv run --frozen wyd-ops gate fast --root /app --jobs N --json"` |
| escala de CPU da máquina | **0,45×** — 1 processo 0,76 s, 4 processos 1,71 s | quatro `python -c` de laço puro em paralelo contra um, três vezes |

**A partida custa ~0,9 s por worker** antes de o domínio tocar a árvore: `argparse`, import do pacote e do
módulo do próprio domínio (o `registry` importa sob demanda). É o preço de isolar cada domínio em processo
próprio — e o que sobra fora das durações somadas que o resumo imprime.

**O `lacunas` gasta 76% em duas fases.** `_confere_somas` (2,39 s) e `_confere_citacoes_wyd_db` (2,49 s)
varrem páginas publicadas linha a linha, com dez regexes por linha; `_confere_status` é ruído (3 ms) e os
bloqueios de decisão custam 0,24 s. É o domínio mais caro do `gate fast` e o único com três passadas sobre
a mesma árvore.

**O `links` é do HTMLParser, não do índice.** 277 páginas em 5,7–7,2 s; a primeira corrida depois da
montagem paga import e I/O de disco e chega a 23 s. `--jobs 1` (tudo em processo, sem `fork`) fica em
7,54 s: no Windows não há `fork`, e o corte entre processos é do Linux.

**O cache compartilhado não compra tempo.** Rodar os 15 domínios em processo, duas vezes com o mesmo
`Workspace`, vale 1,5% — o cache evita leitura repetida dentro de um domínio, não entre domínios, e a
soma já é dominada por regex. Ele fica pelo desenho (uma árvore imutável por execução), não pelo relógio.

**O teto de paralelismo é o núcleo efetivo, não o número de domínios.** Nesta máquina o ganho é ~1,0×:
`--jobs 2` chegou a ser pior que `--jobs 1` (18,29 contra 15,75 s na rodada inicial) e quatro workers
inflam cada domínio (~2,5× em `lacunas`: 4,0 s em processo contra 10,0 s sob concorrência). A sonda de
CPU fecha o diagnóstico — quatro processos de laço puro levam 2,25× o tempo de um (0,45×), ou seja, a
máquina serializa. **O ~2× de teto registrado antes pertence a uma condição com núcleos reais e é o
alvo que `MAX_JOBS=4` persegue; nesta condição ele não se reproduz**, e o gate não deve ser vendido como
ganho de 2× aqui.

### Proposta (não aplicada): custo fixo do container no `make gate` (2026-11-30)

Medido na mesma condição, com `TMP`/`TEMP` fora do `%TEMP%` (o build do Compose trava em arquivo de
metadados no Windows): `docker compose --profile gate run --rm gate bash -lc true` custa **18,82 s** na
primeira execução (checagem de build) e **8,56 s e 7,64 s** nas seguintes; `docker exec` num container
vivo custa **0,52–0,61 s**; `make gate` completo e `make gate-fast` no host, alternados na mesma janela,
**41,74 s e 43,80 s** contra **11,77 s e 13,05 s** (ganho 29,97 s e 30,75 s por par). O custo fixo do container fica, portanto, em
**7,6–18,8 s** por invocação — a faixa citada como 10–24 s é de outra condição (imagem e árvore de
2026-11-26), e o número desta rodada é o daqui.

Segunda medição, na mesma data, com o cache de build já quente (`V`): `docker compose --profile gate run
--rm gate true` leva **12,4–14,9 s** (três execuções; a primeira, 32,8 s, refaz a camada de fontes),
`docker run --rm …:gate true` **2,3–2,8 s** e `docker exec` num container vivo **3,5–8,0 s** — o custo fixo
se divide, portanto, em ~10 s de checagem de build e ~2,5 s de partida do container. `make gate` fica em
**82,9 s** contra **17,0 s** do `make gate-fast` (**20,1 s** de parede), na mesma janela: a mesma ordem de
ganho da medição anterior, com a máquina nesta condição mais lenta dos dois lados. `docker cp` de `wyd-docs/docs/` para um container vivo custa **2,1 s**, então refrescar a árvore da
opção A não é de graça — e o bind mount segue o que o `docker-compose.override.yml` registra (`H`): 2m20s
para o mesmo gate no Windows.

**Opção A — container persistente.** `make gate` sobe um container que fica vivo (`sleep`) e roda o CLI
com `docker compose exec`; o target derruba o container no fim ou o reaproveita. **Ganho medido: ~8,0 s por
invocação** (8,56 s do `run` contra 0,55 s do `exec`) e até ~18 s quando o `run` paga a checagem de build.
Muda: o `Makefile` (targets de subida/descida e o `gate` passando a usar `exec`), nada no CI — runner é
efêmero e cada job sobe o próprio container —, e nada no Dockerfile (a imagem é a mesma). O risco é
imagem velha: a árvore muda, o container não, e um `gate` reaproveitado prova o commit de antes.

**Opção B — ciclo curto no host, `make gate-fast`.** O ciclo curto passa a ser o alvo nativo, e o
container fica só para `make gate` e o CI. **Ganho medido: ~30 s por invocação** (41,74–43,80 s do
`make gate` contra 11,77–13,05 s do `gate-fast`, em pares alternados). Muda: o `Makefile` (só a documentação dos alvos, que já existem), nada no
CI e nada no Dockerfile. O que se perde no ciclo curto é `build`, `links` e o `pytest` do estágio do
container — os três continuam no `make gate` e no CI, e no Windows o `build` exige container de qualquer
forma.

Recomendação, sem aplicar: **B** para o ciclo curto (não muda infraestrutura e corta o custo inteiro) e
**A** apenas para quem roda o `gate` completo repetidas vezes à mão — depurar `links` é o caso real. As
duas exigem pedido explícito para sair do papel.

### Testes PostgreSQL locais

O harness aceita dois modos:

- `WYD_DB_TEST_URL=postgres://user:senha@127.0.0.1:porta/banco` — usado no CI com service container; o `psql` roda no runner. `WYD_DB_TEST_DSN` é o alias aceito pelo mesmo harness para os casos `sqlx`.
- `WYD_DB_TEST_CONTAINER=<nome>` — usado no desenvolvimento; o `psql` roda via `docker exec`. `make db-test` sobe o serviço descartável `db-test` em porta livre quando `WYD_DB_TEST_PORT` não vem definida (o serviço sozinho usa `55432`), aplica a série e roda `sistema_pg` com container e DSN coerentes.

No CI, `wyd-ops/scripts/ci/db-prepare.sh` cria os papéis e `wyd-ops/scripts/ci/apply-series.sh` aplica só os blocos `up`. O container é descartável; nenhuma senha é de produção.

No desenvolvimento, `make db-init` faz o papel do `db-prepare.sh e2e` mais a série: dá `LOGIN` e senha
`test` a `wyd_migrator`, `wyd_portal`, `wyd_game` e `wyd_admin`, aplica a série **como
`wyd_migrator`** (os `ALTER DEFAULT PRIVILEGES FOR ROLE wyd_migrator` de `0001` só valem quando é ele
quem cria as tabelas) e carrega o seed. Sem esse passo, o `DATABASE_URL` do portal autentica mas
recebe `42501` em `portal`.

Os nomes das variáveis de ambiente (dos testes, do Compose, dos binários e dos segredos de CI) têm
um dono único: o `.env.example` da raiz, documentado no `README.md` e verificado pelo domínio
`ambiente` do gate (`make gate-fast`).

### Mapa dos scripts

| Arquivo | Linguagem | Papel | Entrada / saída |
|---|---|---|---|
| `Makefile` (`make gate`) | Make | porta estável do gate; chama o CLI `wyd-ops` no Compose | raiz opcional; exit 0/1/2 |
| `wyd-ops/src/wyd_ops/cli.py` | Python | `full`, `fast`, `check` e saída/JSON | raiz; exit 0/1/2 |
| `wyd-ops/src/wyd_ops/gate/workspace.py` | Python | índice e cache compartilhados | uma instância por execução |
| `wyd-ops/src/wyd_ops/gate/checks/links.py` | Python | links, âncoras, navegação e sintaxe 1.x | `site/` |
| `wyd-ops/src/wyd_ops/gate/checks/lacunas.py` | Python | evidência de lacuna e placar | raiz |
| `wyd-ops/src/wyd_ops/gate/checks/contagens.py` | Python | contagens publicadas | raiz |
| `wyd-ops/src/wyd_ops/gate/checks/censos.py` | Python | censo de fontes e atos | raiz |
| `wyd-ops/src/wyd_ops/gate/checks/workflows.py` | Python | workflow e job agregador citados × `.github/workflows/` | raiz |
| `wyd-ops/src/wyd_ops/gate/checks/skills.py` | Python | skills e páginas de issue | raiz |
| `wyd-ops/src/wyd_ops/gate/checks/caminhos.py` | Python | caminho citado em crase nas páginas, no planejamento e no `AGENTS.md` | raiz |
| `wyd-ops/tests/gate/checks/test_lacunas.py` (um por domínio) | Python | testes de fixture de cada domínio, espelhando `gate/checks/`; o contrato do CLI fica em `wyd-ops/tests/gate/test_comum.py` | `make test-gate` |
| `wyd-ops/tests/gate/fixtures_lacunas.py` (um por domínio) | Python | árvores mínimas por domínio; `wyd-ops/tests/gate/arvore.py` monta o temporário | importado pelos testes |
| `wyd-ops/tests/gate/checks/test_testes.py` | Python | contagem de testes citada, igualdade com o coletor real e a prova do domínio | `make test-gate`; `make prova-testes` |
| `wyd-ops/tests/test_skill_contract.py` | Python | contrato de skill obrigatória nos formulários e skills em disco | `make test-gate` |
| `wyd-ops/src/wyd_ops/github.py` | Python | cliente REST/GraphQL; repetição com backoff e `Retry-After` só em `GET` e no `PUT` do conjunto de labels | `pytest wyd-ops/tests`; usado por `issue status`, `pr metadata` e pelo job `sincronizar` de `.github/workflows/issue-status.yml` |
| `wyd-ops/tests/test_github.py` | Python | retry, `Retry-After`, teto da espera, esgotamento e escrita que não repete | `make test-gate` |
| `wyd-ops/tests/pr/test_metadata.py` | Python | rótulo de área e de tamanho, marco herdado e `--dry-run` sem escrita | `make test-gate` |
| `wyd-ops/tests/issue/test_status.py` | Python | sequência de estado, eco do bot, `--dry-run` sem chamada e a transição com `502`/`429` transitório na fronteira HTTP | `make test-gate` |
| `wyd-ops/tests/test_config.py` | Python | `Settings.de`: raiz absoluta, `planning`/`site` derivados e exit 2 na raiz inexistente | `make test-gate` |
| `wyd-ops/src/wyd_ops/docs/build.py` | Python | monta `.build/docs` e a navegação | `wyd-docs/docs/` |
| `wyd-ops/scripts/ci/db-prepare.sh` | bash | cria os papéis do PostgreSQL de teste; modos `nenhum`, `nologin`, `migrator`, `admin` e `e2e` (o `e2e` libera `LOGIN` dos três papéis de runtime) | URL/psql |
| `wyd-ops/scripts/ci/apply-series.sh` | bash | aplica só os blocos `up` da série | URL/psql |
| `wyd-ops/scripts/ci/e2e-fronteira-papel.sh` | bash | E2E da fronteira de papel: `db-test` no host ou banco do job, `wyd-admin` real e `tests/e2e/fronteira-papel.mjs` | raiz; três DSNs no CI; exit 0/1/2 |
| `wyd-ops/scripts/ci/db-test-prepare.sh` | bash | sobe o `db-test` em `tmpfs` (porta livre), cria os papéis e aplica a série | raiz; `<modo> <usuário-da-série>`; imprime `<container> <porta>` |
| `wyd-ops/scripts/ci/db-schema-local.sh` | bash | prepara o `db-test` (`nologin`/`postgres`) e roda o alvo `sistema_pg` da matriz `pg / schema` | `make db-test`; exit 0/1 |
| `wyd-ops/scripts/ci/shellcheck.sh` | bash | `shellcheck` dos scripts de `ci/`, com a imagem fixa por digest quando o host não tem o binário; dono da versão para o hook e o CI | raiz; exit 0/1 |
| `wyd-ops/src/wyd_ops/gate/checks/pinos.py` | Python | política de pin: action por SHA de 40 hex, imagem de terceiro por digest e digest consistente da mesma imagem entre workflow e Compose | raiz; exit 0/1 |
| `wyd-ops/scripts/ci/check-image-freshness.sh` | bash | frescor da base pinada: digest do arquivo contra o digest da tag no registro | raiz; exit 0/1 |
| `wyd-ops/src/wyd_ops/pr/metadata.py` | Python | rótulo `area/*` por caminho, `size/*` pelo diff e marco herdado da issue fechada | job `metadados`; `--dry-run`; exit 0/1 |
| `wyd-ops/src/wyd_ops/labels/drift.py` | Python | catálogo de `AREAS` × labels do GitHub: cor, descrição, presença e uso; só `GET`, nunca escreve | `wyd-ops labels drift`; exit 0/1 |
| `wyd-ops/tests/labels/test_drift.py` | Python | comparação de cor, descrição, presença e uso, leitura paginada e o comando sem token | `make test-gate` |
| `wyd-ops/src/wyd_ops/gate/checks/rotulos.py` | Python | catálogo de `AREAS` × pastas de topo e crates de `crates/`: pasta ou crate novo sem `area/*` reprova, prefixo morto também | `make gate-fast`; `gate check rotulos` |
| `wyd-ops/src/wyd_ops/issue/status.py` | Python | sequência de estado da issue, troca atômica de label e espelho no Project | evento do GitHub; `--dry-run`; exit 0/1 |
| `wyd-ops/scripts/notificacao/cli.mjs` | Node | entrada do relatório do run: coleta, modelo, resumo, artefato e Slack | `--run`, `--dry-run`; exit 0/1 |
| `wyd-ops/scripts/notificacao/coleta.mjs` | Node | única camada que fala com a API, pelo `gh` autenticado | `GH_TOKEN` do job |
| `wyd-ops/scripts/notificacao/modelo.mjs` | Node | cálculo puro: veredito, tempo de pipeline, consumo de runner, DORA | puro; sem rede |
| `wyd-ops/scripts/notificacao/texto.mjs` | Node | Markdown do resumo e da linha do log | puro |
| `wyd-ops/scripts/notificacao/slack.mjs` | Node | Block Kit, escape, fallback em Unicode e limites | puro; lança em payload inválido |
| `wyd-ops/scripts/notificacao/workflow.mjs` | Node | motivo do job pulado, lido do `if:` do workflow | puro |
| `wyd-ops/tests/node/notificacao.test.mjs` | Node | modelo, render, escape, limites do Slack e domínio de cada job do `ci.yml` | `node --test wyd-ops/tests/node/*.test.mjs` |

Os composites de `.github/actions/` só instalam ferramentas e chamam esses arquivos; não duplicam regra. Um script novo fora deste mapa precisa de issue e dono.

**Regra de dono.** Orquestração de CI — permissão, `if:`, env, ordem e upload de artefato — fica em
`.github/workflows/` e `.github/actions/*/action.yml` (shell). Lógica, coleta de API e formato ficam em
`wyd-ops/src/wyd_ops/` (Python), com teste em `wyd-ops/tests/` (`pytest`): é o caso do estado da issue e
dos metadados do PR. O relatório do run é a exceção que ficou em `wyd-ops/scripts/notificacao/\*.mjs`, com
teste em `wyd-ops/tests/node/` (`node --test`). A regra existe porque só o que é puro dá para provar
sem rede: o aviso antigo tinha 150 linhas de bash que só passavam por `bash -n`, e foi assim que um
`\n` literal e um `|` dentro de link chegaram ao canal.

## 4. Cache, artefatos e limites do plano gratuito

| Recurso | Limite | Uso neste projeto |
|---|---|---|
| Runners padrão em repo público | gratuitos | todos os jobs |
| Cache | 10 GB/repo, 7 dias por entrada | `rust-cache` por crate; pip via `setup-python`; Buildx `type=gha` com escopo `docs-image` (nome do job de então, mantido como chave do cache) |
| Artefatos | 500 MB (Free), 90 dias padrão | cobertura: 2 arquivos por crate, 7 dias |
| GHCR | imagem pública gratuita | `ghcr.io/lucascantarelli/wyd-docs` com SHA, `develop` e `latest` em `develop` |
| CodeQL | incluído | default setup |

Não há `sccache`, registry pago, runner self-hosted nem action de cobertura paga.

## 5. Segurança

- Toda action é pinada por SHA; `sha_pinning_required=true` e `allowed_actions=selected` estão aplicados no repositório. A allowlist cobre GitHub, `Swatinem/rust-cache`, `taiki-e/install-action`, `dtolnay/rust-toolchain` e `docker/*`.
- Dependabot semanal cobre `github-actions`, `cargo` (três crates), `npm` (`/wyd-portal`), `pip`, `docker` (Dockerfile do site) e `docker-compose`; sem ele, o SHA congela o runtime (foi a causa do warning de Node 20).
- Imagem de terceiro entra por tag **e** digest em Dockerfile, Compose e workflow; o domínio `pinos` do gate reprova tag móvel e reprova a mesma imagem com digests diferentes entre workflow e Compose (o caso `postgres:19-alpine` × `postgres:17`). As imagens do próprio repositório (`wyd/*` e `ghcr.io/<dono>/wyd-docs`) ficam fora: a tag delas é contrato de publicação.
- `GITHUB_TOKEN` começa em `contents: read`; `pages: write`, `packages: write` e `pull-requests: write` são concedidos só no job que precisa.
- `checkout` usa `persist-credentials: false` onde o job não publica.
- `SLACK_CI_WEBHOOK` é o secret opcional; os workflows o expõem como `SLACK_WEBHOOK_URL` para a action. Sem ele, o step de aviso é ignorado e o gate continua valendo.
- Nenhum segredo é impresso; `WYD_LAUNCHER_SIGNING_KEY` continua restrito ao `release.yml`.

### 5.1 Política de dependências e retenções (2026-11-27; remedida em 2026-11-29 e corrigida em 2026-12-01)

Medição de 2026-11-27: API pública do crates.io para os crates, `npm view` e `npm audit` para o
portal, `docker buildx imagetools inspect` para as bases e `rustup check` para a toolchain (que
estava em 1.100.0 e tinha 1.100.1 disponível). A regra é subir só o que cabe no mesmo major; major
com breaking fica retido, com o motivo escrito aqui e o caminho de saída.

Remedição de 2026-11-29 (`V`): API do crates.io para cada crate declarado, `npm view` e
`npm audit --package-lock-only` no `wyd-portal`, PyPI para o `mkdocs` e `docker buildx imagetools
inspect` para cada base pinada. Duas linhas estavam erradas: a base do portal é `node:26-alpine`
(a tabela dizia `node:22-alpine`, que não aparece em nenhum `FROM`) e a toolchain declarada já é
1.100.1 no `rust-toolchain.toml`. Nenhuma retenção caiu: `sqlx` 0.9.1, `sha2` 0.11.2 e a pré-release
`mkdocs` 2.0.dev6 continuam sendo as versões mais novas, e os cinco digests pinados são os da tag em
2026-11-29. `next` 16.4.6, `react` 19.3.1 e `react-dom` 19.3.1 seguem sendo as últimas, com
`npm outdated` vazio e 0 vulnerabilidades.

Correção de 2026-12-01 (`V`): API do crates.io e os `Cargo.toml`/`Cargo.lock` dos crates. A linha do
`sha2` dizia **0.11.1** declarado e **0.11.2** como última stable, mas `crates/wyd-db/Cargo.toml`,
`crates/wyd-admin/Cargo.toml` e os dois `Cargo.lock` estão em **0.11.3**, e `0.11.3` é a
`max_stable_version` do crates.io desde 2026-11-30; o `sha2` do `wyd-admin` também não aparecia na
linha. A retenção do `sha2` do `wyd-launcher` caiu no mesmo dia: o crate subiu para `0.11.3` e os
alvos do launcher passaram com `sha2::{Digest, Sha256}` na API nova.

| Dependência | Declarado | Última stable | Decisão |
|---|---|---|---|
| toolchain Rust | 1.100.1 (`rust-toolchain.toml`) | 1.100.1 | **atualizada** (patch, 2026-11-27); a estação ainda rodava 1.100.0 instalado em 2026-11-29, com 1.100.1 já disponível |
| `sha2` (`wyd-db`, `wyd-admin`) | 0.11.3 | 0.11.3 | **atualizada** (patch, 2026-12-01) |
| `regex` (`wyd-launcher`, dev) | 1.13.1 | 1.13.2 | **atualizada** |
| `sqlx` (`wyd-db`, `wyd-admin`) | 0.9.1 | 0.9.1 | **atualizada** (major, 2026-12-01, #286): features `runtime-tokio` + `tls-rustls` (a combinação `runtime-tokio-rustls` saiu na 0.9) e SQL dinâmico do adapter envolto em `AssertSqlSafe` |
| `reqwest` (`wyd-admin`) | 0.13.5 | 0.13.5 | **atualizada** (major, 2026-12-01): a feature de TLS mudou de `rustls-tls` para `rustls` na 0.13 |
| `ed25519-dalek` (launcher e signer) | 2.2.0 → 3.0.0 | 3.0.0 | **atualizada** (2026-11-29): a retenção caiu por `RUSTSEC-2026-0620`, com a re-prova do manifesto e das fixtures feita no mesmo dia |
| `sha2` (`wyd-launcher`) | 0.11.3 | 0.11.3 | **atualizada** (2026-12-01): `sha2::{Digest, Sha256}` em `verify.rs` compila e os alvos do launcher passam |
| `chrono` (transitivo: `tauri-utils` → `serde_with`) | 0.4.45 | 0.4.45 | **risco aceito** (2026-12-07): não mantido (`RUSTSEC-2026-0543`), sem upgrade disponível; não é compilado, só existe no `Cargo.lock` |
| `thiserror`, `tokio`, `tempfile`, `serde`, `serde_json` | — | iguais | nada a fazer |
| `next`, `react`, `react-dom` (`wyd-portal`) | 16.4.6 / 19.3.1 | iguais | nada a fazer; `npm audit` = 0 vulnerabilidades |
| `mkdocs` (`wyd-docs`) | 2.0.dev6 | 1.6.1 stable (pré-release mais nova: 2.0.dev6) | retido: o site é construído no 2.0 dev; Dependabot pip acompanha |
| `postgres:17` | digest pinado | mesmo digest da tag | **pinado**; um digest só nos `services:` de `pg/*` e `portal` do `ci.yml` e no Compose (`docker-compose.yml`: `db` e `db-test`, desde 2026-12-09); igual ao da tag em 2026-11-29 |
| `python:3.15-slim` | digest pinado | mesmo digest da tag | **pinado**; digest igual ao da tag em 2026-11-29, provado pelo `make gate` completo |
| `rust:1.100-slim-bookworm` | digest pinado | mesmo digest da tag | **pinado**; a tag `1.100` acompanha a toolchain 1.100.1 |
| `debian:bookworm-slim` | digest pinado | mesmo digest da tag | **pinado**; digest igual ao da tag em 2026-11-29 |
| `node:26-alpine` | digest pinado | mesmo digest da tag | **pinado**; runtime do portal (`wyd-ops/wyd-portal.Dockerfile`), digest igual ao da tag em 2026-11-29 |

Cada retenção tem motivo e saída declarados; nenhuma sobe só porque existe versão mais nova.

**Exceção de 2026-11-29 — `RUSTSEC-2026-0620`.** `V` (2026-11-29): `cargo audit` nos 10 `Cargo.lock`
reprovava o job `audit e deny` de todo PR por `curve25519-dalek` 4.1.3, que chegava pelo
`ed25519-dalek` 2.2.0; o advisory pede `>=5.1.0`. A retenção de `3.0.0` caiu e o bump em
`crates/wyd-launcher/Cargo.toml` e `crates/wyd-ops-signer/Cargo.toml` levou `curve25519-dalek` a
5.1.0 nos dois `Cargo.lock`, **sem alterar uma linha de Rust**. A re-prova que a retenção pedia passou
no mesmo dia — fixtures byte-exatas, manifesto assinado e ciclo `wyd-ops-sign` → `TrustStore` —, com
`cargo audit` limpo nos 10 lockfiles, `cargo deny` exit 0 e `gate-fast` verde (PR #244, squash
`78e84722` em `develop`). A regra de retenção continua valendo para os outros majors: aqui subiu porque
havia advisory ativo contra a versão retida, não porque existia versão mais nova.

**Exceção de 2026-12-07 — `RUSTSEC-2026-0543`.** `V` (2026-12-07): `cargo audit` passou a acusar o
`chrono` 0.4.45 como **não mantido**, sem upgrade disponível. A cadeia é única e de terceiro:
`wyd-launcher-ui` → `tauri` 2.13.0 → `tauri-utils` 2.11.0 → `serde_with` 3.25.0 → `chrono` — nenhum
`Cargo.toml` do workspace declara o crate, e ele **não é compilado** (`cargo tree --workspace | grep
chrono` = 0, `cargo tree -p wyd-launcher-ui | grep chrono` = 0, nenhum artefato `chrono-*` no
`target/`): aparece no relatório só porque o `cargo audit` varre o `Cargo.lock` inteiro. O risco ficou
**aceito** em `.cargo/audit.toml`, com `ignore` por **ID** de advisory (nunca por crate) e o motivo no
comentário; `wyd-ops/deny.toml` continua com `ignore = []`. Gatilho de revisão: bump de
`tauri-utils`/`serde_with` (o `serde_with` já lista `jiff` e `time` ao lado do `chrono`) ou o crate
voltar a ser compilado — aí o risco deixa de ser teórico. Substituir a crate não está ao alcance deste
repositório: a escolha é do `serde_with`, e um fork de terceiro por um advisory de manutenção custa mais
que o risco.

O digest pinado não se mantém atual sozinho: o domínio `pinos` do gate prova que existe pin, e o
`check-image-freshness.sh` prova que o pin ainda é o da tag. O primeiro é determinístico e roda em todo PR;
o segundo depende de registro e roda no `images.yml` semanal, para não trazer rede ao gate de PR. CVE
dentro da imagem base continua sem scanner: o repositório não tem Trivy nem outra ferramenta instalada,
e a única menção é proposta em `proposta-gestao-github-e-ambientes.md`. Ligar um scanner exige
decisão de allowlist de action, que é ato do dono.

## 6. Regras de branch

A proteção de `develop` e `main` está aplicada e exige:

- PR (sem push direto);
- checks `gate-code`, `gate-db`, `gate-docs`, `gate-security`;
- histórico linear; force push bloqueado;
- bypass apenas para admin, auditado.

`develop` usa `strict=false` para não exigir rebase a cada merge; `main` usa `strict=true`. Os nomes são os jobs agregadores, não os jobs internos da matriz. `main` está arquivada e não é publicada enquanto o release 0.1.0 não reconciliar a história (ADR-OPS-0012).

## 7. Notificação de falha

O job `notificar resultado` roda com `if: always()` — em sucesso e em falha — e executa a action
composta `.github/actions/resultado`, que é **cola fina**: confere se o script existe, roda
`node wyd-ops/scripts/notificacao/cli.mjs` com `GH_TOKEN` e sobe o resumo como artefato. Sem o script o
job falha com `::error::` em vez de seguir sem aviso. A lógica mora em `wyd-ops/scripts/notificacao/`,
na tabela de scripts desta página, em quatro camadas:

1. `coleta.mjs` (impuro) — única camada que fala com a API, pelo `gh` já autenticado: run, jobs
   paginados, commit, PR (título, head e corpo), `closingIssuesReferences` em GraphQL com plano B no
   `Closes #N` do corpo, issue, amostra de runs da branch e cobertura por crate. Toda leitura que
   falha vira `::warning::` e o campo fica ausente;
2. `modelo.mjs` (puro) — calcula o veredito e **duas grandezas separadas**: *tempo de pipeline*
   (relógio do run, primeiro job iniciado → último concluído, sem o job de aviso) e *consumo de
   runner* (soma das durações dos jobs, com o paralelismo = consumo ÷ pipeline). A soma nunca é
   apresentada como tempo do run: com 33 jobs em paralelo ela fica ~9× maior que o relógio;
3. `texto.mjs` e `slack.mjs` (puros) — Markdown do summary e Block Kit, a partir do **mesmo modelo**.
   O Slack escapa `&`, `<` e `>`, emite quebra de linha de verdade, leva o `text` de fallback com
   Unicode (`✅`, nunca `:white_check_mark:`) e recusa payload fora dos limites do Block Kit (50
   blocos, 3000 caracteres por texto, 150 no cabeçalho, 10 campos por seção);
4. `cli.mjs` — junta tudo, escreve `$RUNNER_TEMP/resumo.md`, anexa em `$GITHUB_STEP_SUMMARY` e posta no
   webhook quando `SLACK_WEBHOOK_URL` existe. `--run <id> --repo dono/nome --dry-run` reproduz o
   relatório de um run real fora do Actions e imprime o payload validado sem postar.

O resumo e o Slack são o **mesmo relatório**: título, linha de estado, `Métricas`, um subtítulo por
domínio de jobs e `O que fazer?`, **sem numeração** — o padrão das páginas de documentação.

- **Título** — `PR #N — <título do PR>` quando o run tem PR; sem PR, `<workflow> — <ref>`. É o `text` do
  webhook, então é também o que aparece na notificação do celular e na busca;
- **Estado** — veredito, commit do **head do PR** com autor e assunto (a mensagem do commit de merge não
  informa e fica de fora), ref, evento, ator, issue fechada (`closingIssuesReferences`) e a contagem de
  jobs, sem o job de aviso;
- **Métricas** — tempo de pipeline (do primeiro job iniciado ao último concluído, **sem** o job do
  aviso: a duração do run na API conta fila e aviso e é maior), soma dos jobs (relógio somado, não minuto
  faturado) e paralelismo, cada um com o significado colado no número; lead time (proxy quando é `commit
  do PR → aviso`); falhas na amostra com o **N real** devolvido pela branch (não um 30 fixo); falha →
  próximo verde (intervalo da última falha que teve run verde depois — uma ocorrência, não média; só
  `failure` e `timed_out`, `cancelled` não é incidente); verdes **na amostra** dentro de 7 dias (run
  concluído, não deploy) e cobertura **de linha** por crate, com o escopo do `llvm-cov` ao lado (`wyd-db`
  é `lib`) — `—` quando não há artefato, e leitura quebrada não vira `0%`;
- **Domínios** — `Código`, `Banco de dados`, `Documentação`, `Segurança`, `Imagem`, `Publicação` e
  `Rótulos` (a sentinela semanal de `labels.yml`), pelo prefixo do nome do job. Cada job aparece **uma vez**, com tempo, link no próprio nome e, quando pulado,
  o `if:` que o pulou;
- **Sem domínio** — job sem prefixo conhecido **não vira domínio**: sai num bloco `Sem domínio ❌`
  **depois** dos domínios, o relatório abre com `⚠️ Domínio desconhecido:` **nomeando os jobs** antes das
  métricas e o veredito já é `❌ Falha`. O bloco existe para o job não sumir do dashboard (foi assim que um
  run antigo escondeu 31 jobs) e o `❌` existe para ninguém lê-lo como um domínio a mais;
- **O que fazer?** — a conclusão, sem repetir nome de job: falha primeiro, depois domínio a mapear,
  depois pulo e sucesso.

O título aparece **uma vez**: no Markdown é o `#`, no Slack é o `text`, que o cliente mostra acima do
anexo. Por isso não existe bloco `header` com o mesmo texto nem resumo de fallback com os mesmos números —
antes a mensagem abria com quatro linhas de resumo e logo abaixo vinha o dashboard com os mesmos números,
o que parecia notificação duplicada no `#wyd-ci`. O bloco de jobs é dividido pelo limite de 3000
caracteres, não pelo domínio: a matriz de `clippy+unit` cresce e um domínio sozinho já chegou a 2.051
caracteres.

A regra **um job por canal** é testada: antes o mesmo job aparecia em "mais lentos", em "falhas" e em
"pulados"; agora `node --test` conta as ocorrências do nome no Markdown e no payload do Slack e reprova
quando aparece duas vezes.

São dois guardas, um para cada momento. Antes do merge, o job `scripts` roda
`node --test wyd-ops/tests/node/*.test.mjs`, e o teste lê os nomes de **todo workflow que publica o aviso**
(`ci.yml`, `images.yml` e `code-stable.yml` — a lista sai do diretório, não de uma constante) e reprova o
prefixo que não casaria com domínio nenhum. Não é só o `ci.yml`: `frescor das imagens base` e
`stable / <crate>` reprovariam os runs semanal e diário deles. Depois do merge, o próprio relatório mostra o
bloco, avisa e reprova o run — é o guarda que pega o nome que só existe em runtime e continua valendo
quando a suíte não rodou.

O mesmo aviso sai em **três lugares**, da mesma função: a linha `⚠️ Domínio desconhecido:` do summary, o
bloco equivalente no Slack e a anotação do `cli.mjs`, que emite `::warning::` e `::error::`. A anotação é a
que aparece na página do run, no painel de anotações, sem ninguém precisar abrir o summary nem o
`#wyd-ci`; como ela não interpreta Markdown, a frase não usa crase em nome de job — entre os canais, só
muda o marcador do negrito.

O job sem domínio **reprova o run**: com `jobs.semDominio` preenchido, o `cli.mjs` emite o `::error::` e sai
com código 1, então `notificar resultado` fica vermelho e o veredito do próprio relatório já é `❌ Falha`.
O summary, o artefato e o Slack são escritos antes da saída, para a falha vir acompanhada do aviso que a
explica.

O `\n` literal que o bash produzia (`"*Ref*\n"` em aspas duplas entrega barra invertida + `n`) não
existe mais: o texto é montado em template literal e o teste recusa barra invertida no texto do bloco.

**Rótulos conferidos contra a API (2026-11-28, run `46164575173`).** O aviso publicado dizia `Tempo de
pipeline 1m 31s`, `Consumo de runner 13m 47s`, `Falhas na amostra 1 de 7 (14%)`, `MTTR 27m 25s` e
`Cobertura wyd-db 67,77% · wyd-launcher 92,48%`. Medido contra a API do próprio run: `run_started_at →
updated_at` é **105s** (`1m 45s`), e os 91s publicados são a janela do primeiro job iniciado (`16:20:00`)
ao último concluído antes do aviso (`16:21:31`) — o `notificar resultado` roda depois, em 9s, e a fila do
runner ocupa os 2s restantes. A soma das durações é `836s` com o aviso e `827s` sem ele, o publicado;
faturamento é outro número, porque o GitHub arredonda cada job para cima. O então `MTTR` de `27m 25s` é
**uma** janela: fim do run `#100` (`11:34:10`) até o fim do `#101` (`12:01:35`), não uma média. A amostra
são os runs concluídos do workflow na branch — **7** quando o aviso saiu, **8** agora, com 2 falhas
(`25%`): o próprio run entra assim que conclui, então o denominador muda depois do aviso. A cobertura sai
do artefato `cobertura-<crate>` **deste** run, arquivo `coverage-summary.txt`, coluna `Lines Cover` da
linha `TOTAL`: 67,77% e 92,48% conferem, e o 67,77% é da `--lib` do `wyd-db`. Rótulo que não diga isso —
`MTTR` médio, consumo faturado, run inteiro no relógio, cobertura do crate todo — promete mais do que o
cálculo entrega e reprova na suíte.

**Paridade com o aviso anterior (2026-11-28).** O mesmo run `46138711791` foi renderizado pelo aviso
antigo (artefato `resultado-ci` do próprio run) e pelo CLI
`node wyd-ops/scripts/notificacao/cli.mjs --run 46138711791 --repo lucascantarelli/wyd --dry-run`.
Tempo de pipeline (`1m 26s`) e soma dos jobs (então `Consumo de runner`, `13m 40s`) batem com o `Parede`
e a `Σ Soma dos jobs` antigos:
a diferença é de rótulo e de explicação, não de medição. O que mudou de fato: `Commit` passou do merge
`1eab66b` para o head `f8e51d9`, agora com autor e assunto; `Lead time` passou a contar do commit do
head e ficou marcado como proxy (a execução local às 11:25 UTC mediu `15m 44s`, contra `1m 36s` do
merge — o valor cresce a cada minuto depois do run, e é isso que “proxy” avisa); a amostra foi de
`2 de 16` para `2 de 17` e os verdes de `14` para `15` porque um run entrou na janela de 7 dias;
`Cobertura` usa vírgula decimal; `Sem veredito na coleta` saiu da tabela e virou a coluna "o que
conta" de `Jobs`; e o job pulado passou a dizer o `if:` que o pulou. `node --test wyd-ops/tests/node/*.test.mjs`
cobre modelo, render e limites do Slack com dado em memória.

O job lê o secret `SLACK_CI_WEBHOOK` e o expõe como `SLACK_WEBHOOK_URL`. O secret é configurado em **Settings → Secrets and variables → Actions**. Sem ele, não há Slack, mas o run continua vermelho e o check bloqueia.

## 7.1 Transição de issues

O workflow `issue-status.yml` mantém a sequência `proposta → aceita → em-andamento → em-revisao → Done`.
Ele roda em eventos de issue e em `pull_request_target` (sem checkout do PR), aplica no máximo uma
label `estado/*` em **uma** requisição `PUT /labels` — a troca é atômica desde 2026-11-26 —, ignora o
evento de label que ele mesmo gerou (autor `github-actions[bot]`) e espelha no campo `Status` do Project
quando `PROJECT_TOKEN` existe. A tabela de eventos, as regras de não regressão e o que fazer sem o PAT
estão em `github-mapping.md` §2.2 e `ADR-OPS-0009`; a regressão unitária roda com
`node --test wyd-ops/tests/node/*.test.mjs`.

**Por que o job `metadados` não aplicou nada no PR #243 (2026-11-28).** Não foi permissão nem filtro de
caminho, e o script não tinha defeito: desde 2025-12-08 o GitHub lê o **workflow de
`pull_request_target` na branch padrão**, qualquer que seja a base do PR
([changelog](https://github.blog/changelog/2025-11-07-actions-pull_request_target-and-environment-branch-protections-changes)).
O `metadados` e o `sync-pr-metadata.mjs` só existiam em `chore/ci-centralizacao-proposta` (#242, não
mesclado); `develop` não tinha nenhum dos dois. Prova: o run
[`46140377316`](https://github.com/lucascantarelli/wyd/actions/runs/46140377316) tem **um** job,
`sincronizar estado`, enquanto o `issue-status.yml` da base do PR já declarava `metadados`. O gatilho
também prometia mais do que entregava: `synchronize` e `edited` não estavam em `types`, então push novo
não recalculava tamanho nem herdava milestone, e PR aberto antes do job chegar à padrão não tinha como
ser reprocessado. Correção: os dois tipos entraram em `types` e o `workflow_dispatch` ganhou `pr`, que
reaplica rótulos em PR já aberto sem fechar e reabrir.

## 7.2 Sinais agendados

Quatro sinais rodam fora do PR, de propósito: o gate de PR não depende de rede nem de advisory que
muda sem commit. Um deles não tem workflow próprio: **não existe `security.yml`** (medido em 2026-11-28) — os
jobs de segurança (`analise`, `portal`, `dependency-review`, `workflow-lint`) são jobs do `ci.yml`,
que é quem tem o `schedule`.

| Sinal | Workflow e cadência | O que reprova | Aviso |
|---|---|---|---|
| Advisory, licença e pin | `ci.yml` (`schedule`), segunda 06:00 UTC | `cargo audit`/`cargo deny`, `npm audit` do portal e o domínio `pinos` do gate | `gate-security` → `notificar resultado` |
| Frescor de imagem base | `images.yml`, quarta 07:00 UTC | digest pinado diferente do digest da tag (`check-image-freshness.sh`) | `frescor das imagens base` → `notificar resultado` |
| Toolchain futura | `code-stable.yml`, diário 07:00 UTC | suíte dos três crates com Rust `stable` | `stable / <crate>` → `notificar resultado` |
| Deriva de rótulo | `labels.yml`, segunda 07:30 UTC | catálogo `AREAS` diferente da label do GitHub em cor, descrição, presença ou uso (`wyd-ops labels drift`) | `deriva de rótulo` → `notificar resultado` |

Os quatro usam o mesmo runner padrão e o mesmo `SLACK_CI_WEBHOOK` opcional; sem o secret, o run fica
vermelho do mesmo jeito e o aviso no Slack é ignorado. `workflow_dispatch` permite rodar cada um na hora.
No run de `schedule` do `ci.yml` os jobs de imagem ficam `skipped` (`if: github.event_name != 'schedule'`),
então o que sobra ali é a segurança — e o `notificar resultado` no fim, que também roda em `always()`.

## 8. O que falta (F2–F5)

| Fase | Escopo | Critério de saída |
|---|---|---|
| **F2 — imagem** | Buildx + cache GHA, bases por digest, provenance/SBOM, tags por branch e rollback por SHA **feitos**; runtime nginx unprivileged pendente | PR constrói sem push; smoke 200; rollback por SHA reproduzido |
| **F3 — deploy** | contrato sobre Compose; workflow manual com `environment`; OIDC; smoke e rollback; **provedor de VPS a definir** | nenhum segredo de longa duração; deploy não roda sem alvo |
| **F4 — observabilidade** | métricas de duração/fila/falha e relatório semanal pendentes; sentinela de advisory **feita em 2026-11-27** (`schedule` semanal do `ci.yml`, com `gate-security` e `notificar resultado`); sentinela de imagem **feita em 2026-11-27** (`images.yml` semanal com `check-image-freshness.sh`) | falha das duas sentinelas notifica em menos de 1 min; relatório semanal publicado |
| **F5 — governança** | ruleset, allowlist e ADR-OPS-0012 **feitos**; CODEOWNERS, onboarding e revisão de ADRs pendentes | PR vermelho não mergeia; action fora da allowlist falha |

F2 depende de decisão sobre runtime (nginx) e de medir o build; F3 depende do fornecedor de VPS, não de código.

## 9. Solução de problemas

| Sintoma | Causa provável | Ação |
|---|---|---|
| check obrigatório em "Expected" | workflow com filtro de caminho | remover o filtro ou não exigir o check |
| `psql: command not found` no CI | runner sem cliente | o step instala `postgresql-client`; verificar o log do job `Garantir o psql` |
| `role "wyd_migrator" does not exist` | papéis não criados antes do alvo | rodar `wyd-ops/scripts/ci/db-prepare.sh migrator` com `PGUSER=postgres` |
| `WYD_DB_TEST_URL` ignorada | harness sem `psql` no PATH | instalar cliente ou usar `WYD_DB_TEST_CONTAINER` |
| aviso de Node 20 | action antiga pinada | atualizar o SHA e rodar Dependabot; não usar `ACTIONS_ALLOW_USE_UNSECURE_NODE_VERSION` |
| site não responde no Compose | porta ocupada ou healthcheck falhando | `docker compose logs docs`; `docker compose up -d --wait docs` |

## 10. Skills que o agente deve carregar

| Trabalho | Skill |
|---|---|
| Alterar workflow, Dockerfile ou Compose | `github-actions-docs` (documentação oficial) + `auditar-planejamento` |
| Redigir ou revisar esta página | `documentation-writer` |
| Decidir arquitetura de pipeline | `planejar-sistema` + aprovação do dono |
| Auditar afirmação sem evidência | `auditar-planejamento` |

## 11. O que esta página não cobre

- Deploy de produção: não existe; ver `ADR-OPS-0007`.
- Valores de segredo, DSN ou webhook.
- Gate de sistema por crate além do que `gate-code`/`gate-db` já provam.
- E2E de portal/launcher: não há aplicação executável que justifique o job hoje.

## 12. Proposta de centralização do CI — veredito (2026-11-28)

Revisão das propostas de reorganização do CI, com veredito por item. Medição de 2026-11-27, dos então
`code` 103–138 s, `ci-db` 69–83 s, `security` 41–49 s e `docs` 29–44 s — o que estoura vem de `clippy+unit`
Windows (53 s) e `cobertura` (41 s), não da estrutura. Em 2026-11-28 o pipeline virou **um arquivo**
(`.github/workflows/ci.yml`), com sete actions em `.github/actions/` e **um** job de aviso por run.

### 12.1 Feito

- **Um run por evento, um aviso no fim.** Todo o pipeline de PR/push está em `ci.yml`: código, banco,
  documentação, segurança e imagem no mesmo run, ligados por `needs`, e o job `notificar` como último
  estágio. Antes eram oito workflows, oito runs e oito avisos por push — o defeito era estrutural, não
  de formato.
- **Jobs planos, de propósito.** Chamar domínio como reusable workflow (`uses:`) renomeia o check para
  `code / gate-code`, e o ruleset de `develop` exige `gate-code`, `gate-db`, `gate-docs` e
  `gate-security` com o nome exato. Reusable serve para reaproveitar **passos** (as actions); para
  preservar o nome do check obrigatório, os jobs moram no mesmo arquivo.
- **O aviso é reusable; o gate não.** Desde 2026-12-09 o job `notificar resultado` chama
  `.github/workflows/_notificar.yml` (`workflow_call`) nos quatro workflows que avisam (`ci`,
  `code-stable`, `images` e `labels`), e o check passa a ser `notificar resultado / relatorio do run`.
  Isso não contraria a decisão acima porque o aviso não é check obrigatório: os quatro `gate-*`
  continuam planos no `ci.yml`. O secret entra por nome nas quatro chamadas, não por `secrets:
  inherit`, e o `if: always()` fica no chamador, para o aviso sair em sucesso e em falha.
- **Launcher em dois jobs Windows; a prova de reprodutibilidade é do noturno.** Desde 2026-12-09 o
  antigo `launcher / windows-latest` virou `launcher / teste` (testes do núcleo no Windows) e
  `launcher / release` (build da janela, conferência do executável e da chave embutida, artefato).
  Os dois rodam em paralelo e têm cache próprio: medido em 2026-12-09, o job único somava **11 min 16 s**
  (setup 67 s, teste 29 s, release 4 min 42 s, “build reproduzível” 4 min 44 s, publicação 1 s) e a
  parede passa a ser a do job maior. O passo “Verificar build reproduzível” saiu do PR: ele custava uma
  segunda build inteira e provava pouco — `cargo clean -p wyd-launcher-ui` sem `--release` limpa só
  `target/debug`, e a segunda build terminava em **0,41 s** sem recompilar nada, com os dois hashes
  sempre iguais no run `48319009659`. O script foi corrigido (`cargo clean -p --release`, mais uma
  trava que reprova quando o executável não é removido) e, já honesto, **reprovou**: duas builds locais
  em 2026-12-09, de 4 min 50 s cada, geram executáveis de 7 438 336 bytes que diferem em **24 bytes** —
  o `TimeDateStamp` do COFF em `0x108` e ~22 bytes perto de `0x6CDB35`, com passo de 28 bytes, o padrão
  da tabela de assets que o `tauri-build` embute. Não há build reproduzível do launcher hoje, então a
  prova foi **removida** do CI no mesmo dia por decisão do dono: o job noturno `launcher / repro` não
  existe mais e o script `wyd-ops/scripts/reproducible/build-launcher-twice.sh` fica como ferramenta de
  medição, fora do gate. A afirmação de build reproduzível sai das docs até haver build determinística.
  Medido depois, no run `48328381326`: `launcher / teste` **1 min 13 s** e `launcher / release`
  **2 min 26 s** — os dois começam juntos, então a parede do launcher caiu de 11 min 16 s para 2 min 26 s
  (−78%), e o cache do release passou a ser restaurado (`Cache restored successfully`).
  Perfil próprio de CI: tentado em 2026-12-10, **revertido** no #507 e **recuperado no #515** com a
  causa certa. A primeira tentativa mediu **4 min 53 s** e **5 min 51 s** contra **2 min 33 s** do
  perfil `release` (PR #505), e a leitura da época culpou o perfil. O log mostra o defeito real: o
  `rust-cache` monta a chave com o id do job, o SO, a versão do rustc e o hash do `Cargo.lock` — **o
  perfil não entra nela**. Com `--profile ci` a build escreve em `target/ci`, então a chave antiga
  (`v0-rust-launcher_release-Windows_NT-x64-...`) restaurava só `target/release` e, por já existir,
  não salvava nada: **274** linhas `Compiling` e **351 s** de build no run `48434974773`. Com
  `chave-compartilhada: launcher_ci`, o primeiro run do PR #515 salvou 472 MB com o `target/ci`
  (build **319 s**) e o segundo restaurou: `Cache hit for: v0-rust-launcher_ci-...`, **2** linhas
  `Compiling`, build **64 s** e job **2 min 11 s**, contra **114 s** de build e **2 min 44 s** de job
  do perfil `release` no run `48524802218`. O cache é escopado por branch: o primeiro run em
  `develop` depois do merge não vê a entrada criada no branch do PR e paga a compilação inteira
  (**408 s** no run `48572426263`); o seguinte restaurou e fez **66 s**. O `[profile.release]` e o
  `release.yml` não mudaram: o artefato do jogador continua saindo do perfil de produto.
- **A cobertura é reusable; o gate não.** Desde 2026-12-09 os três jobs de cobertura viraram
  `.github/workflows/_cobertura.yml` (`workflow_call`, P4), chamado por um job `coverage` do `ci.yml`.
  Dentro dele há dois jobs com matriz: `crates` (seis crates sem banco) e `banco` (`wyd-db` e
  `wyd-admin` com PostgreSQL 17). A instalação do `cargo-llvm-cov` e a publicação do artefato existem
  uma vez por job, contra três cópias antes; o `gate-code` agrega o chamador e o check continua
  `cobertura / <crate>`, porque o nome do chamador é `cobertura`.
- **Um relatório por run, para sucesso e falha.** A action `.github/actions/resultado` lê os jobs pela
  API (`actions: read`) e monta uma vez o texto com veredito, run/commit/ref/evento, contagem de jobs,
  soma das durações e a tabela por job (maior primeiro). O texto vai para `$GITHUB_STEP_SUMMARY`, para
  o **log do job** e para o artefato `resultado-ci` — o summary não é legível pela API, log e artefato
  são. No Slack vão o selo, os cinco jobs mais lentos e o botão para o run; o segredo
  `SLACK_CI_WEBHOOK` existe no repositório (aparece mascarado no log) e o `curl --fail` do passo
  fecha com sucesso. Job sem conclusão na coleta (o próprio job de aviso) não entra no total nem no
  veredito.
  Comprovação: run `46091921212` (`pull_request`, commit `6ced372`) — artefato `resultado-ci` com
  `### ✅ ci — sucesso`, `| Jobs | 33 (✅ 32 · ❌ 0 · ⏭️ 1) |`, `| Soma dos jobs | 762s |`, e o run tem
  **um** job `notificar resultado`; no PR, os checks `gate-code`, `gate-db`, `gate-docs` e
  `gate-security` aparecem com o nome exigido pelo ruleset.
- **`gate-agregado`.** Os três laços de `gate-code`, `gate-db` e `gate-security` viraram
  `.github/actions/gate-agregado`, que recebe `nome=resultado` e, no `gate-security`, ignora
  `dependency-review` fora de `pull_request` — o job que só existe em PR não reprova push nem agenda.
  O check obrigatório continua sendo o `gate-*`, nunca os jobs da matriz.
- **`testes-rust`.** `.github/actions/testes-rust` (setup + `fmt` opcional + clippy com `-D warnings` +
  test) atende `verify`; `args` e `fmt` vêm da matriz, então crate novo ou alvo novo não copiam
  passos. O job `esqueleto`, que existia só para os sistemas ainda sem comportamento, saiu em
  2026-12-04: os sete crates entraram nas matrizes de `fmt` e `verify`.
- **`testes-pg`.** `.github/actions/testes-pg` instala o `psql` pela `psql-pronto`, cria os papéis,
  aplica a série quando pedida e roda o alvo. O service container `postgres:17` por digest continua no
  workflow, o único lugar que pode declará-lo.
- **`psql-pronto` e `grants-portal`.** `.github/actions/psql-pronto` garante o cliente `psql` no
  runner; `postgres-pronto`, `testes-pg` e o job `portal` chamam a mesma action, então o `apt-get
  install postgresql-client` existe em um lugar só. `.github/actions/grants-portal` é o dono do
  `DO $$` que prova o grant de `0001`: `USAGE` em `portal`, `INSERT` em `portal.person` e nenhum
  acesso a `game`. O job `portal` roda o bloco pelo `psql` do runner; o `compose-db` roda o mesmo SQL
  dentro do container, com `servico: db`, e a falha continua nomeando papel, schema e tabela.
- **`imagem`.** `.github/actions/imagem` é buildx + cache GHA por escopo + login/push com
  `GITHUB_TOKEN` + fumaça HTTP. Os jobs `imagem-docs` e `imagem` (matriz `wyd-server`, `wyd-admin`,
  `wyd-portal`) usam a mesma action; os três serviços tinham Dockerfile e nenhum workflow, então o
  Dockerfile nunca era exercitado. Em PR constrói e faz fumaça (`/health` nas duas sondas, `/` no
  portal); em push de `develop` publica `:sha` e `:dev`. `latest` segue exclusiva do site e **não há
  deploy em tag** (ADR-OPS-0012).
- **Scan de CVE da imagem (Trivy).** Roda dentro da action `imagem`, na imagem recém-construída:
  `--vuln-type os --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1`, ou seja, falha o job só no
  que tem correção disponível. Não é `aquasecurity/trivy-action`: a allowlist de actions do repositório
  aceita só `docker/*`, `dtolnay/*`, `Swatinem/*` e `taiki-e/*`, então o binário roda pela imagem
  `aquasec/trivy` pinada por digest, com `--image-src docker` (usa o daemon local, sem pull de
  registro). O primeiro run (commit `2ae25e3`) encontrou CVE-2025-6020 (`libpam`, HIGH, correção em
  `1.5.2-6+deb12u3`) em `wyd-server`/`wyd-admin` e CVE-2026-124851 (`libzstd1`) no site: o digest
  pinado de `debian:bookworm-slim` não trazia o pacote já publicado no arquivo. O runtime das três
  imagens aplica `apt-get update && apt-get upgrade` antes de copiar o binário (`wyd-docs` usa
  `dist-upgrade` para trazer dependências novas e invalidar o cache de layer), e `wyd-server` e
  `wyd-docs` foram reconstruídos e escaneados à mão: `0` HIGH/CRITICAL. Run de fecho: `46095134592`
  (33 jobs, ✅ sucesso, artefato `resultado-ci`).
- **Aviso rico, no nível do `deprecated`.** O relatório traz veredito, ref/commit/ator, **parede** do
  run (`run_started_at` → `updated_at`), jobs ok/falha/pulado, **consumo de runner** e o
  **paralelismo** (consumo ÷ tempo de pipeline), os cinco mais lentos e a lista de falhas com link do
  log de cada job. O
  Slack usa Block Kit com cor por resultado (verde/vermelho), emojis e campos; a cobertura por crate
  entra quando o artefato `cobertura-*` existe. O resumo em Markdown tem tabela com link por job e vai
  para o summary, para o log e para o artefato `resultado-ci`.
  Em 2026-11-28 a montagem saiu do bash para `wyd-ops/scripts/notificacao/` (`node --test` no lugar de
  `bash -n`) e passou a separar **tempo de pipeline** de **consumo de runner**. O conteúdo de cada
  campo, a paridade com o aviso anterior e a prova estão em §7 — esta lista não repete a medição.
- **Metadados de PR e de marco, sem action de terceiro.** `wyd-ops pr metadata`
  (`wyd-ops/src/wyd_ops/pr/metadata.py`, job `metadados` do `issue-status`) aplica `area/*` por caminho,
  `size/*` pelo diff e herda o milestone da issue que o PR fecha, com `--dry-run` que só lê; `wyd-ops/scripts/ci/fechar-milestone.sh` (job `marco` do `release`) fecha o
  marco da versão final e abre o minor seguinte, ignorando `-rc.N`. Ambos usam `gh`/API com o
  `GITHUB_TOKEN` do job, porque a allowlist de actions só aceita `docker/*`, `dtolnay/*`, `Swatinem/*`
  e `taiki-e/*`.
- **Deriva de rótulo, fora do gate.** `wyd-ops labels drift`
  (`wyd-ops/src/wyd_ops/labels/drift.py`) compara o catálogo de `AREAS` com as labels reais — cor,
  descrição, presença e uso — e lista cada divergência, inclusive label `area/*` fora do catálogo e
  área que nenhum item usa. É **só leitura** (`GET /labels` e `GET /issues?state=all`): lista **todas**
  as divergências e sai `1` quando existe pelo menos uma; fica fora do `gate fast` porque o gate roda
  sem rede e sem token, e um check que chama a API deixaria de caber no ciclo curto. A leitura roda no
  `labels.yml`, semanal (segunda, 07:30 UTC), com o mesmo `notificar resultado` dos outros sinais.

  O `--json` é o contrato que o agente lê — ele não precisa abrir `drift.py`. As chaves seguem o resto
  do CLI, em inglês e `snake_case`: `ok` é `true` só sem divergência, `summary` é a frase do resumo
  humano, `areas` é o tamanho de `AREAS`, `labels` e `items` são o que o repositório devolveu e
  `divergences[]` tem uma entrada por ponto, na ordem do catálogo e depois alfabética dos extras. `type`
  é `ausente` (área sem label), `cor`, `descrição`, `sem-uso` (nenhum item carrega a label) ou `extra`
  (label `area/*` fora do catálogo); `github` é `null` quando a label não existe, `catalog` é `null` no
  `extra`, e só o lado do GitHub traz `usage`:

  ```json
  {
    "ok": false,
    "summary": "15 área(s) do catálogo × 46 rótulo(s) e 249 item(ns) do GitHub: 2 divergência(s)",
    "areas": 15,
    "labels": 46,
    "items": 249,
    "divergences": [
      {
        "type": "sem-uso",
        "name": "area/wyd-ops-signer",
        "github": {"color": "1d76db", "description": "Sistema wyd-ops-signer", "usage": 0},
        "catalog": {"color": "1d76db", "description": "Sistema wyd-ops-signer"}
      }
    ]
  }
  ```

  Exemplo recortado da leitura de 2026-11-30, que devolveu duas entradas; com qualquer divergência o
  comando sai `1`, e com zero sai `0` com `"divergences": []`.
- **Custo aceito.** As imagens rodam em todo PR, sem filtro de caminho: Dockerfile quebrado só aparece
  quando alguém builda, e um build em matriz paralela custa menos que a imagem errada.
- **Agenda.** `ci.yml` também roda semanalmente (segunda, 06:00 UTC): o advisory envelhece sem commit e
  o run agendado reaproveita os mesmos gates, **menos os jobs de imagem** — `imagem-docs` e `imagem`
  têm `if: github.event_name != 'schedule'`, porque build sem publicação não antecipa nada. `code-stable`
  (diário, toolchain `stable`) e `images` (frescor de digest, quarta) seguem workflows próprios, cada run
  com o seu aviso.
- **Pages fora do pipeline de PR.** O job `publicar` saiu do `ci.yml` para o `pages.yml` (`on: push:
  branches: [develop]` e `workflow_dispatch`). No `ci.yml` ele aparecia como `skipped` em **todo** PR, sem
  provar nada; o `gate-docs` continua obrigatório no `ci.yml`. O gate roda de novo no `pages.yml` porque o
  `deploy-pages` só aceita artefato do próprio run — `upload-pages-artifact` de outro workflow não é
  consumível.

O que isso dá de DORA sem serviço externo: duração por job e soma por run (lead time de integração),
taxa de falha por run e o link direto para o run lento.

### 12.2 Viável e não feito

Nada em aberto. O que restava da lista de 2026-11-27 foi fechado em 2026-11-28: tag de release e
changelog (§13), scan de CVE na action `imagem` e CODEOWNERS em `.github/CODEOWNERS`.

### 12.3 Não viável como proposto

- **Rodar só nos arquivos alterados com check obrigatório.** Filtro de caminho em workflow cujo check é
  obrigatório deixa o check em `Pending` e trava o merge — o mesmo motivo da §1. Alternativa: manter o
  check obrigatório e encurtar o job (cache, matriz, `fail-fast`), ou filtrar **dentro** do workflow e
  manter um agregador sempre presente (o filtro externo exigiria action nova, sujeita à allowlist).
- **Um workflow por estágio (lint, build, test).** Aumenta o fan-out de checks e a fila; legibilidade se
  ganha com estágios **dentro** do workflow via `needs`, que é o que a §1 já faz por domínio.
- **`master` como produção rodando tudo.** O padrão é `develop` e `main` está arquivada (ADR-OPS-0012);
  trocar o modelo é decisão de arquitetura.
- **Testes de performance.** Não há alvo nem harness; criar agora seria inventar escopo de jogo sem
  página aceita.

### 12.4 Pendente por decisão do dono

Runtime nginx (F2) e provedor de VPS/OIDC (F3): nenhum é bloqueio técnico do CI atual. Em 2026-11-28 o
dono decidiu os três itens que faltavam — SemVer `vX.Y.Z[-rc.N]` (§13), CODEOWNERS com dono único
(`.github/CODEOWNERS`) e Trivy na action `imagem` (sistema operacional da imagem, HIGH/CRITICAL com
correção disponível, falha o job). F5 fecha com isso.

## 13. Política de versionamento e release (2026-11-28)

Decisão do dono: SemVer, com a tag como fonte da versão. Vale para tag, release e imagem.

- **Formato.** `vX.Y.Z` para release e `vX.Y.Z-rc.N` para candidato; `0.y.z` até o `0.1.0`. A tag é
  anotada e nasce em `main`, a branch de release (ADR-OPS-0012).
- **Validação.** O job `release` confere o nome da tag contra `^v[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?$`
  antes de assinar o manifesto: tag fora do padrão é recusada, não vira release.
- **Changelog.** As notas saem de `gh release create --generate-notes` (PRs mergeados desde a tag
  anterior) e sobem junto do manifesto assinado, no mesmo job.
- **Marco.** Release final fecha o milestone da versão (`X.Y.Z` ou `vX.Y.Z`) e abre o minor seguinte;
  `-rc.N` não fecha nada. O job avisa quando o marco ainda tinha issue aberta e fecha assim mesmo — a
  tag é a fonte da versão.
- **Imagem.** `:sha` e `:dev` acompanham `develop`; `:latest` é exclusiva do site enquanto não existe
  release. Imagem com a tag da versão entra quando a primeira tag `v*` for criada — hoje o CI não
  publica em tag e não há tag no repositório (`git tag --list 'v*'` vazio).
- **Nada de versão dentro do código.** Não há `VERSION` nem workspace: enquanto isso, a tag é a única
  fonte e nenhum `Cargo.toml` é reescrito pelo CI.

### 13.1 Entrada de changelog (modelo)

A entrada descreve o que mudou para quem consome o projeto; ela não repete commit nem lista de arquivo.
Mesmo molde dos outros templates: seção por tipo, área com dono, breaking explícito, PR, crédito e prova.

```markdown
## vX.Y.Z — AAAA-MM-DD

### 💥 Breaking
- **<área>** — <o que quebra e o que fazer> (#PR) — migração/rollback: <comando ou "não se aplica">

### ✨ Novo
- **<área>** — <comportamento observável> (#PR) — créditos: @autor

### 🔧 Correções
- **<área>** — <defeito e causa> (#PR)

### 🧰 Interno (CI, docs, dependências)
- **<área>** — <o que mudou no pipeline ou na doc> (#PR)

### ✅ Prova
- run: <link do run> · artefatos: `resultado-ci`, `cobertura-<crate>`
- gate: `PASS (full, <duração>)`
```

Regras da entrada: **área** é a pasta dona (`wyd-db`, `wyd-docs`, `wyd-ops`, ...); **breaking** só com
o que exige ação de quem consome; **créditos** citam o autor do PR, não o agente; **prova** aponta o run
e o artefato que sustentam o texto. Sem seção vazia: tipo sem item não aparece.
