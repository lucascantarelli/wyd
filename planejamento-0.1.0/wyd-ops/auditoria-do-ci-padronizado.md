# Auditoria do CI padronizado — medidas, desvios e propostas

> Pergunta: "onde o `.github/` repete regra, matriz ou job, e qual reusable ou action composta remove a repetição sem mudar o desenho do pipeline?"
> Público: dono do produto, arquitetura, `wyd-ops` e agentes
> Dono: frente `wyd-ops` (medição); o desenho do pipeline é de [`docs/planos/pipeline-ci-cd.md`](docs/planos/pipeline-ci-cd.md)
> Base: `AGENTS.md` §7 e §9; `pipeline-ci-cd.md` §2–§5; `make doc-build`; os 9 workflows e as 10 actions compostas do `.github/`
> Revisado em: 2026-12-09 (medidas históricas); reestruturação aplicada em 2027-01-01

**Atualização 2027-01-01:** as medidas de §2 são do estado de 2026-12-09. A reestruturação de 2027-01-01 juntou `fmt`+`verify` no reusable `_rust.yml`, passou o `db-init` pela action `imagem`, adicionou `setup-uv`, barras e cartão de indicadores na notificação e o teste Node `ci-integridade`. Na simplificação seguinte, `build-binarios`/`binarios-linux` e a action `setup-node` foram removidos (`bots_carga` e `portal` compilam com cache; `portal` usa `actions/setup-node` direto) e `setup-rust` ficou com `salvar-cache`. O estado vigente fica em `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`; `pipeline-ci-cd.md` §2/§3/§8.1 foram atualizados.

**Estado:** auditoria medida em **2026-12-09**. As propostas P1 (aviso em reusable), P2 (grants do portal), P3 (cliente do PostgreSQL) e P4 (cobertura em reusable) foram aplicadas em **2026-12-09**; P5, P7 e P8 esperam decisão do dono e P6 tem veredito "não fazer". Nenhum verificação obrigatório, gatilho ou piso mudou com elas.

---

## 1. Escopo, dono e por que esta página mora na raiz do sistema

Esta página mede a camada de CI e lista o que repetir. Ela **não** substitui o plano: o desenho de workflow, job, gatilho, permissão e verificação continua em [`docs/planos/pipeline-ci-cd.md`](docs/planos/pipeline-ci-cd.md). Aqui ficam a medida, a evidência reproduzível, os desvios e as propostas com veredito.

Ela fica em `planejamento-0.1.0/wyd-ops/` e não em `docs/`, como a [auditoria de organização](auditoria-de-organizacao.md), por uma razão medida: o censo conta todo `.md` de `*/docs/` e o número é do dono único em `2026-12-09`. A tentativa de abrir uma página em `docs/planos/` fez o domínio `contagens` reprovar em quatro citações de dois donos (`planejamento-0.1.0/wyd-ops/wyd-ops-0.1.0.md` e `planejamento-0.1.0/GAP_INVENTORY.md`): página de planejamento, páginas de documentação, `proposto` e fontes. Atualizar esses dois donos seria mudança de documento alheio a esta auditoria; a raiz do sistema é onde o repositório já guarda auditoria e proposta que não são página de censo.

**O que esta página não faz:** não muda verificação, não muda `paths`, não muda piso de cobertura, não muda permissão e não decide reaproveitamento. Cada proposta de §4 espera o dono.

**Efeito colateral medido da abertura:** esta página mudou a linha `Páginas de planejamento` do dashboard do `wyd-ops` (`wyd-ops-0.1.0.md` §4) de **42** para **43** (`V`, 2026-12-09). A linha é medida por `find planejamento-0.1.0/wyd-ops -name '*.md'`: 43 na árvore com esta página e 42 no commit anterior (`8c689723`), conferido com `git ls-tree -r --name-only 8c689723^ planejamento-0.1.0/wyd-ops | grep -c '\.md$'`. Todo `.md` do sistema entra, inclusive os da raiz, que não são página de censo.

**Por que a linha e o censo divergem:** são duas medidas de donos e recortes diferentes. A linha do dashboard conta **arquivo por caminho** — qualquer `.md` sob a pasta do sistema, com ou sem cabeçalho, inclusive auditoria e proposta da raiz. O censo por estado, impresso pelo `make doc-build`, conta **página por árvore e por estado**: só as duas árvores de documentação (`wyd-docs/docs/` e `planejamento-0.1.0/<sistema>/docs/`), classificadas pelo cabeçalho (`aceito`, `proposto`, `rejeitado` ou sem linha). Esta página mora na raiz do sistema e tem `**Estado:**` de auditoria, fora das três classes de censo. Por isso a abertura somou 1 na linha do dashboard e 0 no censo: **43 na linha e 33 `.md` em `planejamento-0.1.0/wyd-ops/docs/`** (`find planejamento-0.1.0/wyd-ops/docs -name '*.md'`, 2026-12-09), sem nenhuma citação do censo mudar.

## 2. Medidas

### 2.1 Tamanho e jobs por workflow

| Workflow | Linhas | Jobs |
|---|---|---|
| `.github/workflows/ci.yml` | 896 | 21 |
| `.github/workflows/_cobertura.yml` | 238 | 2 |
| `.github/workflows/_notificar.yml` | 46 | 1 |
| `.github/workflows/release.yml` | 237 | 2 |
| `.github/workflows/issue-status.yml` | 117 | 2 |
| `.github/workflows/labels.yml` | 67 | 2 |
| `.github/workflows/code-stable.yml` | 63 | 2 |
| `.github/workflows/images.yml` | 48 | 2 |
| `.github/workflows/pages.yml` | 52 | 1 |
| **Total** | **1.764** | **35** |

`ci.yml` concentra 51% das linhas e 60% dos jobs da camada. Números refeitos em 2026-12-09 com
`wc -l.github/workflows/*.yml` e a contagem de chave de job de 2 espaços depois de `jobs:`; a linha de
`_notificar.yml` e o job novo de `ci.yml` entraram com P1, P2/P3 tiraram 32 linhas de `ci.yml`
(1.163 → 1.131) sem mudar job nenhum, e P4 levou os três jobs de cobertura para `_cobertura.yml`:
`ci.yml` caiu para 896 linhas e 21 jobs, e o reusable tem 238 linhas e 2 jobs.

### 2.2 Reuso existente

| Referência | Usos |
|---|---|
| `actions/checkout` | 31 |
| `./.github/actions/setup-rust` | 12 |
| `actions/upload-artifact` | 7 |
| `actions/setup-python` | 6 |
| `taiki-e/install-action` | 4 |
| `./.github/actions/resultado` | 4 |
| `./.github/actions/postgres-pronto` | 3 |
| `./.github/actions/psql-pronto` | 3 |
| `./.github/actions/verificação-agregado` | 3 |
| `./.github/actions/testes-rust` | 2 |
| `./.github/actions/imagem` | 2 |
| `./.github/actions/grants-portal` | 2 |
| `./.github/actions/docs-check` | 2 |
| `./.github/workflows/_notificar.yml` | 4 |
| `./.github/workflows/_cobertura.yml` | 1 |
| `./.github/actions/testes-pg` | 1 |

As 10 actions compostas somam 539 linhas: `./.github/actions/imagem` 168, `./.github/actions/testes-pg` 75, `./.github/actions/grants-portal` 54, `./.github/actions/testes-rust` 43, `./.github/actions/verificação-agregado` 43, `./.github/actions/resultado` 37, `./.github/actions/setup-rust` 36, `./.github/actions/postgres-pronto` 34, `./.github/actions/docs-check` 33 e `./.github/actions/psql-pronto` 16 (`wc -l.github/actions/*/action.yml`, 2026-12-09).

**Reusable workflow:** dois, ambos com `workflow_call`. `.github/workflows/_notificar.yml` entrou em
2026-12-09 por P1 e é chamado pelos quatro workflows que notificam; `.github/workflows/_cobertura.yml`
entrou na mesma data por P4 e é chamado só pelo `ci.yml`. O resto do reuso continua em action composta,
que roda dentro do chamador.

### 2.3 Como reproduzir

```bash
# linhas e jobs por workflow (PyYAML, um job por chave de 2 espaços sob jobs:)
python - <<'EOF'
from pathlib import Path
import yaml
for p in sorted(Path('.github/workflows').glob('*.yml')):
    d = yaml.safe_load(p.read_text(encoding='utf-8'))
    print(p.name, len(p.read_text(encoding='utf-8').splitlines()), len(d.get('jobs') or {}))
EOF

# reuso por referência
grep -rhoE "uses: [^ ]+".github/workflows.github/actions \
  | sed 's/uses: //; s/@.*//' | sort | uniq -c | sort -rn

# duplicações literais das próximas seções
grep -n "postgres:17@sha256".github/workflows/ci.yml
grep -rn "postgresql-client".github/actions.github/workflows
grep -rn "name: notificar resultado".github/workflows
grep -c "timeout-minutes".github/workflows/*.yml
```

Estado medido, sem desvio: os 33 jobs declaram `timeout-minutes`; o domínio `pinos` confere 86 referências de action e 32 de imagem, todas com SHA; os 9 workflows declaram `permissions` no topo; `concurrency` existe em todos os que podem sobrepor execução.

### 2.4 Matrizes de crate

| Onde | Linhas | Crates |
|---|---|---|
| `ci.yml` job `fmt` | 53–72 | 9: `wyd-db`, `wyd-launcher`, `wyd-protocol`, `wyd-net`, `wyd-core`, `wyd-sim`, `wyd-bots`, `wyd-admin`, `wyd-server` |
| `ci.yml` job `verify` | 94–123 | os mesmos 9, com `os` por crate |
| `ci.yml` job `coverage` | 231–250 | 6: `wyd-launcher`, `wyd-net`, `wyd-sim`, `wyd-core`, `wyd-bots`, `wyd-server` |
| `.github/workflows/code-stable.yml` | 30–37 | 2: `wyd-db`, `wyd-launcher` |

A lista de 9 aparece duas vezes, com os mesmos nomes e ordem; a terceira lista é subconjunto declarado (cobertura de `wyd-db` e `wyd-admin` tem job próprio). São **26 entradas** de enumeração que só mudam juntas — 9 em `fmt`, 9 em `verify`, 6 em `coverage` e 2 em `code-stable.yml`, contadas por `- crate:`, não por linha: cada entrada ocupa 2 ou 3 linhas, e a linha do intervalo (§2.4) não mede a entrada.

## 3. Desvios

Cada desvio traz o caminho, a linha e o que medir para vê-lo. "Impacto" diz o que quebra ou o que custa, não uma opinião de estilo.

| # | Desvio | Evidência | Impacto |
|---|---|---|---|
| D1 | Job de notificação copiado em 4 workflows — **resolvido por P1 em 2026-12-09** | `ci.yml:1090` (21 linhas), `code-stable.yml:50`, `images.yml:36`, `labels.yml:55` (18 linhas cada) — mesmo `permissions`, mesmo `SLACK_WEBHOOK_URL`, mesmo checkout, mesma chamada a `resultado`, mesmo `if: always()` | 75 linhas idênticas; corrigir o caminho de notificação exige 4 edições, e uma pode ficar para trás |
| D2 | Serviço PostgreSQL declarado 6 vezes | `ci.yml:299, 311, 415, 739, 841, 1055` — mesmo `postgres:17@sha256:97fb…`, mesmo `env`, mesmas `ports`, mesmo healthcheck; `coverage-db` usa dois no mesmo job | 5 blocos `services:`; subir a versão do PG exige 6 edições no mesmo arquivo |
| D3 | Lista de crates repetida nas matrizes | `ci.yml:53–72` e `ci.yml:94–123` idênticas nas 9 entradas; `ci.yml:231–250` com 6; `code-stable.yml:30–37` com 2 | crate novo entra em uma matriz e falta na outra; o job `verify` passaria sem compilar o crate |
| D4 | Cliente do PostgreSQL instalado em 3 lugares — **resolvido por P3 em 2026-12-09** | eram `ci.yml:866` (job `portal`), `postgres-pronto/action.yml:24` e `testes-pg/action.yml:48`; hoje há **um** `postgresql-client` em `.github/actions/psql-pronto/action.yml:14` | a mesma decisão "o runner não traz `psql`" em três cópias; uma delas podia perder o `apt-get update` |
| D5 | Bloco de cobertura em 3 jobs — **resolvido por P4 em 2026-12-09** | eram `Instalar cargo-llvm-cov` em `ci.yml:260, 333, 437` e `Publicar resumo e LCOV` em `ci.yml:270, 394, 451`; hoje são **2** de cada, em `_cobertura.yml` (`crates` e `banco`) | três cópias de instalação e publicação; nome de artefato e formato do resumo podiam divergir |
| D6 | Job `portal` refaz papel, série e grants — **grants resolvidos por P2 em 2026-12-09** | `ci.yml:906` (psql por `psql-pronto`), `:923` (`db-prepare.sh e2e`), `:935` (`apply-series.sh`), `:939` (chamada a `grants-portal`; o `DO $$` saiu do YAML) | o contrato `wyd_portal` × `game` tinha dois donos: a série de migrations e o YAML |
| D7 | A action `./.github/actions/verificação-agregado` recebe lista livre de `nome=resultado` | `ci.yml:631, 791, 987`; validação em `.github/actions/verificação-agregado/action.yml:26–43` | erro de digitação vira `job '' terminou com ''`; entrada nova fora da lista não reprova nada |
| D8 | Todo PR roda os 22 jobs do `ci.yml` | nenhum `paths:` em `.github/workflows`; decisão registrada em `pipeline-ci-cd.md` §5 | PR de documentação paga `launcher` e `bots_carga`; o tempo de parede vira o gargalo, não o custo |
| D9 | Imagem construída em uma arquitetura | `imagem/action.yml` sem input de `platforms` e sem QEMU | não há imagem `linux/arm64`; o plano do PDF pede multi-arch |
| D10 | `release`, `pages` e `issue-status` não notificam | `grep -rn "SLACK_WEBHOOK_URL".github/workflows` acusa só `ci.yml`, `code-stable.yml`, `images.yml` e `labels.yml` | tag e publicação podem falhar sem aviso no canal |
| D11 | `ci.yml` com 1.110 linhas e 22 jobs | §2.1 | ler, revisar e comparar mudança de verificação custa mais a cada job novo |

Sem desvio, medido: `persist-credentials: false` nos 33 checkouts; `actions/checkout` e `upload-artifact` pinados por SHA; Trivy, SBOM e provenance no `imagem`; Dependabot para `github-actions` em `.github/dependabot.yml`.

## 4. Propostas

Tipo é **reusable** (workflow com `workflow_call`, um job por chamada, isolamento e permissão próprios) ou **composite** (passos dentro do job chamador). Ganho é a linha medida que sai ou o dono que passa a ser único. **P1 a P4 foram aplicadas em 2026-12-09**; P5, P7 e P8 foram decididas pelo dono na mesma data (não fazer) e P6 recebeu "não fazer" na auditoria.

| # | Proposta | Tipo | Ganho medido | Risco | Veredito |
|---|---|---|---|---|---|
| P1 | Notificação em reusable, previsto `.github/workflows/_notificar.yml` | reusable | D1: 75 linhas em 4 cópias viram 1 workflow e 4 chamadas; 1 dono do texto e das permissões | baixo: `secrets: inherit`, job `if: always()` e `permissions` do chamador precisam de teste nos 4 gatilhos | **feito em 2026-12-09** |
| P2 | Grants do portal em composite, previsto `.github/actions/grants-portal/action.yml` | composite | D6: 22 linhas de `DO $$` viram 1 chamada; o contrato passa a ter um dono só | baixo: o SQL é o mesmo, muda o lugar; falha continua nomeando papel, schema e tabela | **feito em 2026-12-09** |
| P3 | Instalação do cliente em composite, previsto `.github/actions/psql-pronto/action.yml` | composite | D4: 3 cópias viram 1; `postgres-pronto` e `testes-pg` passam a chamar o mesmo passo | baixo: 1 passo de `apt-get`; precisa `if: command -v psql` preservado | **feito em 2026-12-09** |
| P4 | Cobertura em reusable, previsto `.github/workflows/_cobertura.yml` | reusable | D5: três jobs (`coverage`, `coverage-db`, `coverage-admin`) com instalação e publicação iguais; 1 matriz e 1 publicação | médio: piso, `--ignore-filename-regex` e nome de artefato diferem por crate; matriz precisa de `include` | **feito em 2026-12-09** |
| P5 | Banco em reusable, previsto `.github/workflows/_banco.yml` | reusable | D2: o serviço, o papel e a série passam a ter um dono para `pg` e `coverage-db` | médio-alto: serviço é por job, o banco da cobertura usa dois e o job `pg` tem matriz de 12 entradas | **não fazer — decisão do dono em 2026-12-09** |
| P6 | Lista de crates por `fromJSON` | — | D3: 26 entradas de enumeração viram um bloco só | o `include` já carrega `os` e `args` por crate; a economia é pequena e o YAML fica menos legível | **não fazer** |
| P7 | Filtro por caminho com grafo de dependências | — | D8: menos jobs por PR | contraria decisão registrada: `pipeline-ci-cd.md` §5 proíbe filtrar check obrigatório por caminho | **não fazer — decisão do dono em 2026-12-09** |
| P8 | Imagem multi-arquitetura | composite | D9: `linux/amd64` + `linux/arm64` | QEMU dobra o tempo de build sem alvo ARM declarado | **não fazer agora — decisão do dono em 2026-12-09** |

### 4.1 O que cada veredito quer dizer

- **fazer primeiro:** remove a maior duplicação com o menor risco; nenhuma mudança de verificação.
- **fazer:** remove duplicação com risco conhecido e testável no próprio job.
- **não fazer:** o ganho em linha não paga a perda de legibilidade ou de dado por crate.
- **decisão sua:** muda contrato de verificação ou custo de runner; precisa de escolha do dono, não de refactor.

## 5. Critério de medição antes/depois das propostas aplicadas

O critério é objetivo: o mesmo comando, na mesma árvore, antes e depois; e o resultado do job no CI, não a aparência do YAML. "Antes" é o estado de 2026-12-09 medido em §2–§3.

### 5.1 P1 — notificação

| O que contar | Onde | Antes | Depois aceito |
|---|---|---|---|
| linhas dos jobs de notificação | `awk` no bloco do job em cada workflow, ou `grep -c` do intervalo medido em §3 | 75 | ≤ 30 somando o reusable e as 4 chamadas |
| workflows que notificam | `grep -rln "SLACK_WEBHOOK_URL".github/workflows` | 4 | 4 (nenhum perde o aviso) |
| chamadas ao reusable | `grep -rn _notificar.github/workflows` | 0 | 4 |
| mensagem por execução | log do job `notificar`/`notify` no run de PR e de agenda | 1 por workflow | 1 por workflow, sem duplicata |

**Medido depois (V, 2026-12-09):** 4 chamadas ao reusable; 14 linhas no job do `ci.yml` e 12 em cada um
dos três agendados, mais 14 no job do reusable: **64 linhas**, contra 75 antes, com **um** dono das
permissões e do texto. As **30** previstas não foram alcançadas: cada chamador precisa de `needs`,
`if: always()`, `permissions`, `with` e `secrets`, então a chamada tem 12 linhas e não 6. O aviso por
execução continua 1 por workflow, e o nome do check passa a ser `notificar resultado / relatorio do run`.

**Não conta como prova:** YAML mais curto com o secret faltando (`secrets: inherit` esquecido) ou job que não roda em `workflow_dispatch`.

### 5.2 P2 — grants do portal

| O que contar | Onde | Antes | Depois aceito |
|---|---|---|---|
| ocorrências de `has_schema_privilege('wyd_portal'` | `grep -rn` em `.github/` | 1, em `ci.yml` | 1, na action |
| linhas do bloco `DO $$` no workflow | `ci.yml:902–923` | 22 | 0 no workflow |
| job `portal` verde | run de PR com o job `portal` | verde | verde, com a mesma mensagem de falha quando o grant some |

**Não conta como prova:** mover o SQL sem rodar o job; o `psql` do job tem de executar o bloco da action.

**Medido depois (V, 2026-12-09):** o `DO $$` saiu do YAML — `grep -c "DO \$\$".github/workflows/ci.yml`
agora é **0**, e o único arquivo de `.github/` com `has_schema_privilege('wyd_portal'` é
`.github/actions/grants-portal/action.yml`. As **duas** chamadas usam o mesmo SQL: o job `portal`
(`ci.yml:939`, `psql` do runner) e o job `compose-db` (`ci.yml:813`, `servico: db`, `psql` dentro do
container) — o segundo nasceu depois da auditoria e herdou o bloco copiado. As **22 linhas** de uma
cópia viraram **1 chamada de 5 linhas**; a action soma 54 linhas, porque carrega o SQL, os dois modos
de execução e a documentação do contrato.

### 5.3 P3 — cliente do PostgreSQL

| O que contar | Onde | Antes | Depois aceito |
|---|---|---|---|
| ocorrências de `postgresql-client` | `grep -rn` em `.github/` | 3 arquivos | 1 action, chamada por `postgres-pronto`, `testes-pg` e `portal` |
| instalação dentro de workflow | `grep -rn "apt-get install".github/workflows` | 1 (`ci.yml:866`) | 0 |
| jobs verdes que usam banco | `pg`, `portal`, `coverage-db` no run de PR | verdes | verdes |

**Não conta como prova:** remover o `apt-get update` e deixar o passo depender da sorte do runner.

**Medido depois (V, 2026-12-09):** `postgresql-client` aparece em **1** arquivo de `.github/`
(`.github/actions/psql-pronto/action.yml`), contra 3; `grep -rn "apt-get install".github/workflows`
volta **0**; a action é chamada por `postgres-pronto`, `testes-pg` e pelo job `portal` (3 usos). O
`if: command -v psql` foi preservado, com o `apt-get update` dentro do mesmo passo.

### 5.4 P4 — cobertura

| O que contar | Onde | Antes | Depois aceito |
|---|---|---|---|
| passos `Instalar cargo-llvm-cov` | `grep -c` em `.github/workflows` | 3 | 2, um por job do reusable |
| passos `Publicar resumo e LCOV` | idem | 3 | 2, um por job do reusable |
| jobs de cobertura no `ci.yml` | chave de job sob `jobs:` | 3 | 0; um chamador `coverage` |
| artefatos `cobertura-*` por run | artefato do run | 8 (6 crates + `wyd-db` + `wyd-admin`) | 8, mesmos nomes |
| nome do check | lista de checks do run | `cobertura / <crate>` | `cobertura / <crate>`, sem mudança |

**Medido depois (V, 2026-12-09):** `_cobertura.yml` tem dois jobs — `crates` (matriz de 6) e `banco`
(matriz de 2, `wyd-db` e `wyd-admin`) —, **2** instalações e **2** publicações contra 3 de cada; o
`ci.yml` caiu de 1.131 para **896** linhas e de 23 para **21** jobs; o `gate-code` agrega só o chamador
`coverage`. `make doc-build` mediu 9 workflows e 33 jobs, com `pinos` em 86 referências de action e 32
de imagem — uma imagem a menos, porque o service `postgres` passou de três blocos para dois.

O run de `develop` `48319009659` (head `0e3e88c8`) fechou com **57 jobs, 56 em sucesso, 0 falha e 1
pulado** (`dependency-review`, que só existe em PR); os oito checks `cobertura / …`, o `gate-code` e o
aviso saíram em sucesso. A primeira execução do reusable falhou nas duas entradas de `banco` porque
`workflow_call` **não herda** o `env:` de topo do chamador: `PGHOST`, `PGPASSWORD` e `PGDATABASE`
passaram a ser declarados dentro de `_cobertura.yml`.

**Não conta como prova:** apagar a matriz de `wyd-db` e deixar o piso de 85% só no `--summary-only`; o
recorte de `bin/` e `tests/` tem de continuar no passo do relatório.

## 6. O PDF de planejamento: o que é adotável e o que é rejeitado

O documento recebido descreve um pipeline poliglota com entrypoints por branch, reusables `_stage-*`, `crate-deps.json`, `paths-filter`, `CARGO_TARGET_DIR` por crate, Vue em `portal/` e Python em `ops/`. A comparação é premissa a premissa; "contraria" nomeia a decisão já registrada.

| Premissa do PDF | Medido aqui | Veredito | Decisão que ele contraria, quando rejeitado |
|---|---|---|---|
| Reusable `_notify-slack.yml` com `slackapi/slack-github-action` | notificação existe, mas via `resultado` e scripts próprios que publicam resumo, artefato e DORA | **adotar em parte (P1); rejeitar a action** | trocar a action perderia o relatório que o canal já recebe |
| Reusable `_stage-quality.yml` com lint → compile → test | jobs `fmt`, `verify`, `cli`, `scripts` já encadeiam por `needs` | **adotar o conceito (P4, P5); rejeitar o arquivo** | o `_stage` do PDF junta stacks que aqui têm checks e pisos distintos |
| `_stage-docker.yml` multi-arch com Trivy | Trivy, SBOM e provenance já existem no `imagem`; falta `platforms` | **adotar só o multi-arch (P8)** | — |
| Entrypoints `ci-dev-branches` / `ci-develop` / `ci-main` | um `ci.yml` por evento, com `needs` | **rejeitar** | `pipeline-ci-cd.md` §5: check obrigatório não pode ser filtrado por caminho; `ci.yml` é a verificação de PR |
| `_detect-targets.yml` + previsto `.github/crate-deps.json` + `dorny/paths-filter` | nenhum `paths:`; 22 jobs por PR | **rejeitar agora; decisão do dono (P7)** | `pipeline-ci-cd.md` §5 e §2, que fixam a verificação em todo PR |
| `CARGO_TARGET_DIR=target/<crate>`, `Cargo.lock` por crate | workspace Cargo único, um `Cargo.lock`, 11 pacotes | **rejeitar** | `AGENTS.md` §4, `ADR-OPS-0001` (executado em 2026-12-04) |
| `portal/` em Vue.js | portal em Next.js + TypeScript, job `portal` roda `npm run build` | **rejeitar o caminho e a stack** | o job `portal` já prova a stack real |
| Python em `ops/` | sem ferramenta Python em `wyd-ops/` | — | — |
| crate `ops-signer` | não existe crate com esse nome; a assinatura é `wyd-manifest-sign`, no `wyd-launcher` | **rejeitar** | `AGENTS.md` §4 |
| SHA completo, `contents: read`, `concurrency`, Dependabot | já aplicados: `pinos` confere 86 referências e 32 imagens; Dependabot versionado | **já cumprido** | — |

Veredito: **viável em parte**. O desenho de reusable é o que falta aqui, mas o recorte que paga é pequeno e conhecido (P1, P4, P5); a estrutura de entrypoints, o grafo de dependências e o layout de build por crate contradizem decisões registradas e não entram sem decisão explícita do dono.

## 7. O que fica aberto

1. **`pipeline-ci-cd.md` §3 desatualizado:** a linha de `gate-code` diz "matriz de 3 crates" e o §2.4 mede 9 em `fmt` e 9 em `verify`. Quem corrige é o dono do plano; esta auditoria não editou a página.
2. **Sem notificação em `release`, `pages` e `issue-status` (D10):** se o canal deve receber tag e publicação, é decisão do dono.
3. **P5, P7 e P8: decididas em 2026-12-09 — não fazer.** O dono manteve os cinco blocos de `services:`
   onde estão (P5), todo job em todo PR (P7; a regra de `pipeline-ci-cd.md` §5 continua valendo) e uma
   arquitetura por imagem (P8; sem alvo ARM declarado, QEMU só dobraria o tempo).
4. **Stash:** `wip: job db-init no CI` continua na lista, sem toque; o trabalho interrompido não foi refeito nem descartado.
5. **P1 a P4 aplicadas, o resto intacto:** desde 2026-12-09 o aviso é o reusable `_notificar.yml`, chamado pelos quatro workflows; os grants do portal e a instalação do `psql` moram em `.github/actions/grants-portal` e `.github/actions/psql-pronto`; a cobertura é o reusable `_cobertura.yml`, com matriz `crates` (6) e matriz `banco` (`wyd-db` e `wyd-admin`). Os checks e os nomes de check obrigatório continuam como medidos aqui; P5, P7 e P8 foram decididas em 2026-12-09 e P6 está recusada.
