# Scripts de CI e relatório do run — migração para o CLI `wyd-ops`

> Pergunta: "os scripts em JS e shell que sobraram em `wyd-ops/scripts/` devem virar subcomando do CLI
> Python? Em que ordem, com que prova, e o que **não** vale a pena migrar?"
> Público: `wyd-ops`, arquitetura e quem opera o CI
> Dono: frente `wyd-ops`
> Base: `ADR-OPS-0006` e `ADR-OPS-0010` (gate único no CLI); `docs/devops/index.md` §7 e §7.1;
> `docs/planos/metricas.md` §2
> Revisado em: 2026-11-30

**Estado:** aprovado em **2026-11-30**, com a fase 0 executada no mesmo dia (§3.2). As fases 1–4
seguem aprovadas na ordem abaixo, uma por PR; esta página é o dono do critério de cada uma.

## 1. O que já saiu de `scripts/`

O pedido original era tirar o gate da pasta de scripts do site, onde ele era grande e lento. Isso está
feito e não é mais assunto desta página: `gate` e montagem do site são o CLI `wyd-ops`
(`wyd-ops/src/wyd_ops/`), o `preparar.py` e o `gate.sh` não existem mais, e o site publicado é a árvore
real `wyd-docs/docs/`.

O que resta em `wyd-ops/scripts/` são **oito módulos `.mjs`** e os scripts de shell da tabela — sete
antes da fase 0 e seis depois dela, porque `check-pins.sh` virou o domínio `pinos`:

| Pasta | Scripts | Runtime | Chamado por |
|---|---|---|---|
| `scripts/ci/` | `apply-series.sh`, `check-image-freshness.sh`, `db-prepare.sh`, `db-schema-local.sh`, `fechar-milestone.sh` | bash + `psql`/`gh`/`docker` | jobs do `.github/workflows/ci.yml`, `.github/actions/testes-pg`, `images.yml`, `release.yml` |
| `scripts/pre-commit/` | `cargo-fmt-crates.sh` | bash + `cargo` | hook `cargo-fmt` do `.pre-commit-config.yaml` |
| `scripts/notificacao/` | `cli.mjs`, `coleta.mjs`, `modelo.mjs`, `texto.mjs`, `slack.mjs`, `workflow.mjs` | Node 26 | `.github/actions/resultado` → job de aviso |
| `scripts/` | `sync-issue-status.mjs`, `sync-pr-metadata.mjs` | Node 26 | `.github/workflows/issue-status.yml` |

## 2. Custo e ganho medidos (`V`, 2026-11-30)

Medido na árvore de trabalho, sem alteração durante a medição, Node 26.13.0 e `uv` do repositório:

| Comando | Resultado |
|---|---|
| `node --test wyd-ops/tests/unitario/*.test.mjs` | exit **0**, 44 testes, **0,42 s** de parede |
| `uv run --project wyd-ops pytest wyd-ops/tests -q` | exit **0**, **16,9 s** de parede |
| `uv run --project wyd-ops wyd-ops gate fast --root .` | exit **0**, `gate: PASS (fast, 11,8s)` |

Duas leituras que decidem o resto:

1. **O tempo que doía já foi resolvido pelo CLI.** O ciclo curto roda em ~12 s sem MkDocs e sem Docker.
   Nenhum script restante está nesse caminho: eles rodam em job próprio, fora do gate.
2. **Migrar o relatório não acelera nada.** A suíte Python leva ~40× o tempo da suíte Node. Quem migra
   ganha **uma linguagem só** (e pydantic/rich no lugar de validação escrita à mão), não ganha segundos.
   Portanto a ordem abaixo é por **risco e reuso**, não por velocidade — e cada fase tem de provar que
   não piorou o job que a executa.

## 3. Veredito por script

| Script | Linhas | O que faz | Veredito |
|---|---:|---|---|
| `sync-pr-metadata.mjs` | 121 | rótulo de área por caminho, rótulo de tamanho pelo diff, milestone herdado da issue fechada | **migrar — fase 1** |
| `sync-issue-status.mjs` | 402 | sequência `proposta → aceita → em-andamento → em-revisao → Done`, troca atômica de label e espelho no Project | **migrar — fase 2** |
| `check-pins.sh` | 82 | ação de terceiro por SHA de 40 hex e imagem por digest; offline | **feito — fase 0; apagado em 2026-11-30** |
| `notificacao/*.mjs` | 1268 | relatório do run (coleta, modelo, Markdown, Block Kit, veredito) | **migrar — fase 3** |
| `fechar-milestone.sh` | 57 | valida `vX.Y.Z`, fecha o marco e abre o minor seguinte | **migrar — fase 4** |
| `check-image-freshness.sh` | 87 | digest pinado contra o digest da tag no registro | **manter shell** |
| `db-prepare.sh` | 41 | papéis de `db/roles.sql` via `psql` | **manter shell** |
| `apply-series.sh` | 27 | aplica o bloco `-- migrate:up` da série via `psql` | **manter shell** |
| `db-schema-local.sh` | 46 | orquestra Compose, cópia para o container e `cargo test` | **virar alvo do `make`** |
| `pre-commit/cargo-fmt-crates.sh` | 16 | `cargo fmt` só dos crates alterados | **manter shell** |

### 3.1 Por que os quatro de `psql` e o hook ficam

- **`db-prepare.sh` e `apply-series.sh` rodam dentro do container do PostgreSQL**, e às vezes dentro de
  outro repositório de trabalho (`/tmp/wyd-root`). Levar Python para lá é instalar interpretador no lugar
  onde a única ferramenta garantida é `psql`; o ganho seria de estilo, com custo de imagem e de tempo.
- **`check-image-freshness.sh` depende de rede e de `docker buildx imagetools`.** Ele roda de propósito
  fora do gate de PR; reescrever não muda o veredito e tira a única coisa que ele tem de bom: ser curto.
- **`cargo-fmt-crates.sh` é hook de pre-commit.** Hook precisa funcionar antes de qualquer `uv sync`;
  Python aqui criaria a dependência que o hook não pode ter.
- **`db-schema-local.sh` é orquestração de Docker e Cargo**, não regra: o lugar dele é o `Makefile`, ao
  lado de `db-up`/`db-down`, para deixar de ser um caminho que só quem leu este repositório conhece.

### 3.2 Por que `check-pins.sh` é o primeiro (fase 0)

Ele é **offline, determinístico e barato**, e hoje só descobre ação sem SHA depois do push, no job
`pinos` do `ci.yml`. Como domínio do gate, a mesma regra passa a rodar no `make gate-fast` — o mesmo
ciclo curto de ~12 s que já pegou layout, caminho e skill antes do commit. É o único item desta proposta
em que migrar **melhora o tempo de feedback** em vez de só padronizar.

A regra é a mesma do script: `.github/**` com `uses:` por SHA de 40 hex; `Dockerfile` e
`docker-compose*.yml` rastreados (`git ls-files`) com `@sha256:`; `docker run`/`pull` de workflow; e a
isenção das imagens construídas neste repositório (`wyd/*` e `ghcr.io/<dono>/wyd-docs`). Nada de rede.

**DoD:** `wyd-ops gate check pinos --root .` verde na árvore atual; job `pinos` do `ci.yml` chamando o
domínio; o script apagado no mesmo PR; `AGENTS.md` §9 e `docs/devops/index.md` com o nome novo.

**Executado em 2026-11-30.** O domínio `pinos` (`wyd-ops/src/wyd_ops/gate/checks/pinos.py`) entrou no
registro e roda no `gate fast`; medição na árvore: **60** referências de action (20 locais e 40 de
terceiro) e **18** de imagem, **0** reprovadas — o mesmo conjunto e o mesmo exit 0 do script que saiu.
O job `pinos` do `.github/workflows/ci.yml` passou a chamar `uv run --frozen wyd-ops gate check pinos`
com `uv sync --project wyd-ops --frozen`, e o script de shell foi apagado no mesmo conjunto de mudanças.
Testes de fixture cobrem action por tag, `FROM` sem digest, imagem de workflow sem digest, action local
e alias de estágio. O custo está no job, não no relatório: ele ganhou a instalação do uv, que o job de
documentação já pagava; o ganho é o `gate fast` reprovar antes do push, que nenhum script de CI fazia.

## 4. Fases de migração para o CLI

Regra geral de todas as fases: **um script por PR**, o `.mjs`/`.sh` antigo apagado no mesmo PR (nada de
dois donos), paridade provada antes do merge e `metricas.md` §2 atualizado na mesma entrega.

### 4.1 Fase 1 — `wyd-ops pr metadata`

O menor e o único sem teste hoje. Ganha teste de tabela para as três regras puras (prefixo → área,
linhas do diff → tamanho, `Closes #N` → milestone) e pydantic para a configuração de rótulos, que hoje é
uma lista solta no meio do script.

**Paridade:** rodar o comando em `--dry-run` no PR que o motivou e comparar a saída com a do `.mjs`.
**DoD:** job `metadados` do `issue-status.yml` chamando o CLI; `.mjs` removido; teste novo em
`wyd-ops/tests/` cobrindo as três regras e o caminho "milestone já definido à mão não é sobrescrito".

### 4.2 Fase 2 — `wyd-ops issue status`

O estado da issue é contrato (o board espelha a label), então a ordem é **teste primeiro**: as regras
puras (`currentState`, `canAdvance`, `isSelfEvent`, `nextLabelSet`, `planUnlabeled`) são portadas com a
tabela de casos que `tests/unitario/sync-issue-status.test.mjs` já prova, e só depois a troca atômica e
o espelho no Project. `urllib` para a API e GraphQL, sem dependência nova.

**Paridade:** `workflow_dispatch` num PR e numa issue de teste, comparando labels e `Status` antes e
depois; o eco `github-actions[bot]` continua ignorado.
**DoD:** teste Python com a mesma cobertura de casos; `sync-issue-status.mjs` e seu teste Node removidos
no mesmo PR; `docs/github-mapping.md` §2.2 e `ADR-OPS-0009` com o comando novo.

### 4.3 Fase 3 — `wyd-ops notify report`

O maior e o mais arriscado: ele roda `if: always()` no fim de **todo** run, e um defeito ali apaga o
aviso justamente quando o run falha. Duas condições antes de começar:

1. **Paridade byte a byte.** O método já foi usado em 2026-11-28 para comparar o aviso antigo com o
   novo: renderizar o mesmo run pelo `.mjs` e pelo Python (`--dry-run`) e diferenciar o Markdown, o
   payload do Block Kit e o código de saída. Diferença de rótulo é decisão registrada; diferença de
   número é regressão.
2. **Custo do job medido.** O job de aviso hoje não tem Python. A migração acrescenta `setup-uv` +
   `uv sync --frozen` (~10–20 s com cache) em troca de 0,4 s de suíte. Se a parede do job crescer mais
   que isso — ou se o cache do runner não segurar — a fase é **recusada** e o relatório fica em Node,
   com esta página registrando o motivo. Consistência não justifica atrasar o aviso de todo run.

O desenho é o mesmo do CLI: `pydantic` para o modelo do relatório (run, jobs, commit, PR, issue, DORA,
cobertura), módulos puros para cálculo/texto/Block Kit e um módulo impuro que fala com `gh` — a mesma
separação que `coleta`/`modelo`/`texto`/`slack` já tem, para o teste continuar sem rede.

**DoD:** relatório do mesmo run idêntico entre as duas implementações; job de aviso com parede medida
antes/depois; `scripts/notificacao/` removido; `docs/devops/index.md` §7 e `.github/actions/resultado`
apontando para o CLI; `node --test` deixa de existir no repositório.

### 4.4 Fase 4 — `wyd-ops release milestone`

Roda uma vez por release, então é a última: validação de `vX.Y.Z[-rc.N]`, fechamento do marco e abertura
do minor seguinte. O ganho é tirar a aritmética de string do `bash` e deixar o SemVer num só lugar.

**DoD:** `release.yml` chamando o CLI; `fechar-milestone.sh` removido; teste com tag válida, candidato
(`-rc.N` não fecha nada) e tag fora da política.

## 5. Como cada fase é verificada

```bash
uv run --project wyd-ops pytest wyd-ops/tests -q          # unidade e integração
uv run --project wyd-ops wyd-ops gate fast --root .       # ciclo curto, sem Docker
docker compose --profile gate run --rm gate              # gate completo (Linux)
```

Paridade da fase 3, com o run real que motivou o formato:

```bash
node wyd-ops/scripts/notificacao/cli.mjs --run <id> --repo lucascantarelli/wyd --dry-run > /tmp/antes.md
uv run --project wyd-ops wyd-ops notify report --run <id> --repo lucascantarelli/wyd --dry-run > /tmp/depois.md
diff /tmp/antes.md /tmp/depois.md
```

Critério de aceite comum: `gate fast` verde, container verde, script antigo apagado e nenhuma citação
morta no gate `caminhos`.

## 6. Risco

| Risco | Efeito | Mitigação |
|---|---|---|
| duas implementações convivendo | o job usa uma, o teste prova a outra | script antigo apagado no mesmo PR da fase |
| relatório divergir em número | aviso errado no `#wyd-ci` sem ninguém notar | paridade byte a byte no mesmo run antes do merge |
| job de aviso mais lento | o último job de todo run fica mais caro | parede medida antes/depois; fase recusada se piorar |
| regressão na transição de issue | issue volta para `proposta` ou perde o estado | teste portado primeiro, paridade em `workflow_dispatch` |
| Python onde não existe interpretador | script quebra dentro do container do banco | `psql` e hook ficam em shell (§3.1) |

## 7. O que esta proposta não faz

- Não mexe em `db-prepare.sh`, `apply-series.sh` nem no hook de `cargo fmt` — os três seguem em shell.
- Não muda a política de rótulos, a sequência de estados nem o formato do relatório.
- Não instala `httpx`/`requests`: a API é `gh` e o webhook é `urllib`, como hoje.
- Não cria workflow novo nem job de segurança: o `pinos` da fase 0 é domínio do gate e o job existente
  passa a chamá-lo.
- Não promete ganho de tempo fora da fase 0: as demais fases trocam linguagem, não segundos (§2).
