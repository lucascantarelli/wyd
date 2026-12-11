# Scripts de CI e relatório do run — migração para o CLI `wyd-ops`

> Pergunta: "os scripts em JS e shell que sobraram em `wyd-ops/scripts/` devem virar subcomando do CLI
> Python? Em que ordem, com que prova, e o que **não** vale a pena migrar?"
> Público: `wyd-ops`, arquitetura e quem opera o CI
> Dono: frente `wyd-ops`
> Base: `ADR-OPS-0006` e `ADR-OPS-0010` (gate único no CLI); `docs/devops/index.md` §7 e §7.1;
> `docs/planos/metricas.md` §2
> Revisado em: 2026-11-30

**Estado:** aprovado em **2026-11-30**, com a **fila encerrada** no mesmo dia: as fases 0, 1 e 2
entraram (§4, §5.1 e §5.2), a fase 3 foi **recusada por critério não atendido** (§5.3) e a fase 4 ficou
**fora da fila** (§5.4). Não existe fase seguinte nesta proposta — §6 registra o estado de cada uma e o
que a reabre. Na revisão de olhos novos, cada número foi remedido na árvore, o inventário de §1 e §3
virou uma tabela só, e saíram as seções que só repetiam DoD ou risco.

## 1. Inventário do que resta em `scripts/` (`V`, 2026-11-30)

O gate e a montagem do site já saíram e não são mais assunto desta página: `gate` e `site` são o CLI
`wyd-ops` (`wyd-ops/src/wyd_ops/`), o `preparar.py` e o `gate.sh` não existem mais, e o site publicado é
a árvore real `wyd-docs/docs/`.

O que resta são **seis módulos `.mjs`** e **seis scripts de shell** — oito antes das fases 1 e 2, que
apagaram `sync-pr-metadata.mjs` e `sync-issue-status.mjs`, e sete scripts de shell antes da fase 0, que
apagou `check-pins.sh` (82 linhas):

| Script | Linhas | Runtime | O que faz | Chamado por | Veredito |
|---|---:|---|---|---|---|
| `sync-pr-metadata.mjs` | 121 | Node 26 → Python | rótulo de área por caminho, rótulo de tamanho pelo diff, milestone herdado da issue fechada | `issue-status.yml`, job `metadados` | **feito — fase 1; apagado em 2026-11-30** |
| `sync-issue-status.mjs` | 402 | Node 26 → Python | sequência `proposta → aceita → em-andamento → em-revisao → Done`, troca atômica de label e espelho no Project | `issue-status.yml`, job `sincronizar` | **feito — fase 2; apagado em 2026-11-30** |
| `notificacao/*.mjs` (seis) | 1268 | Node 26 | relatório do run (coleta, modelo, Markdown, Block Kit, veredito) | `.github/actions/resultado`, job de aviso de todo run | **recusada — §5.3** |
| `fechar-milestone.sh` | 57 | bash + `gh` | valida `vX.Y.Z[-rc.N]`, fecha o marco e abre o minor seguinte | `release.yml` | **manter shell — opcional (§5.4)** |
| `check-image-freshness.sh` | 87 | bash + `docker buildx` | digest pinado contra o digest que a tag aponta no registro | `images.yml` | **manter shell** |
| `db-prepare.sh` | 41 | bash + `psql` | cria os papéis do cluster (`wyd_owner` a `wyd_read`) e concede `CREATE` ao migrator | `.github/actions/testes-pg` (matriz `pg`) | **manter shell** |
| `apply-series.sh` | 27 | bash + `psql` | aplica o bloco `-- migrate:up` de cada migration, em ordem de nome | `.github/actions/testes-pg` (matriz `pg`) | **manter shell** |
| `db-schema-local.sh` | 46 | bash + `docker` + `cargo` | orquestra Compose, copia a série para o container e roda `sistema_pg` | ninguém no CI; uso local no host | **virar alvo do `make`** |
| `pre-commit/cargo-fmt-crates.sh` | 16 | bash + `cargo` | `cargo fmt` só dos crates alterados | hook `cargo-fmt` do `.pre-commit-config.yaml` | **manter shell** |

## 2. Custo e ganho medidos (`V`, 2026-11-30)

Medido na árvore de trabalho, sem alteração durante a medição, Node 26.13.0 e o `uv` do repositório:

| Comando | Resultado |
|---|---|
| `node --test wyd-ops/tests/node/*.test.mjs` | exit **0**, testes, **0,38 s** de parede (2,8 s com o arquivo da guarda de CI, medido em 2026-12-07) |
| `uv run --project wyd-ops pytest wyd-ops/tests -q` | exit **0**, testes (remedido em 2026-12-11; eram 365 em 2026-12-06), **18,2 s** de parede na aprovação; **34,7 s** remedidos em 2026-11-30 com a suíte de então. Quebra por arquivo: `wyd-ops/docs/planos/plano-de-testes.md` §Cobertura |
| `uv run --project wyd-ops wyd-ops gate fast --root .` | exit **0**, `gate: PASS (fast, 14,0s)` |

Três leituras que decidem o resto:

1. **O tempo que doía já foi resolvido pelo CLI.** O ciclo curto roda em ~14 s sem MkDocs e sem Docker.
   Nenhum script restante está nesse caminho: eles rodam em job próprio, fora do gate.
2. **Migrar script não acelera nada.** A suíte Python leva ~50× o tempo da suíte Node na medição da
   aprovação (~90× com os números remedidos). Quem migra ganha
   **uma linguagem só** (e pydantic/rich no lugar de validação escrita à mão), não ganha segundos.
3. Portanto a ordem é por **risco e reuso**, não por velocidade — e cada fase tem de provar que não
   piorou o job que a executa.

## 3. Por que os de `psql`, o hook e o frescor ficam

- **`db-prepare.sh` e `apply-series.sh` rodam dentro do container do PostgreSQL**, e o host nem tem
  `psql`. Levar Python para lá é instalar interpretador no lugar onde a única ferramenta garantida é
  `psql`; o ganho seria de estilo, com custo de imagem e de tempo.
- **`check-image-freshness.sh` depende de rede e de `docker buildx imagetools`.** Ele roda de propósito
  fora do gate de PR; reescrever não muda o veredito e tira a única coisa que ele tem de bom: ser curto.
- **`cargo-fmt-crates.sh` é hook de pre-commit.** Hook precisa funcionar antes de qualquer `uv sync`;
  Python aqui criaria a dependência que o hook não pode ter.
- **`db-schema-local.sh` é orquestração de Docker e Cargo**, não regra: o lugar dele é o `Makefile`, ao
  lado de `db-up`/`db-down`, para deixar de ser um caminho que só quem leu este repositório conhece.

## 4. Fase 0 — o pin como domínio do gate (executada em 2026-11-30)

`check-pins.sh` era o único item **offline, determinístico e barato**, e descobria ação sem SHA só depois
do push, no job `pinos` do `ci.yml` — que a revisão de 2026-11-30 removeu, porque o `gate-docs` já roda
`gate full`. Como domínio do gate, a mesma regra passou a rodar no
`make gate-fast`. É o único item desta proposta em que migrar **melhora o tempo de feedback** em vez de
só padronizar.

A regra implementada é a do script: `.github/**` com `uses:` por SHA de 40 hex; `Dockerfile` e
`docker-compose*.yml` rastreados (`git ls-files`) com `@sha256:`; `docker run`/`pull` de workflow; e
isenção das imagens construídas neste repositório (`wyd/*` e `ghcr.io/<dono>/wyd-docs`). Nada de rede.

**DoD:** `wyd-ops gate check pinos --root .` verde; o CI reprovando pelo `gate-docs` (`gate full`), sem
job próprio; o script apagado no mesmo PR; `AGENTS.md` §9 e `docs/devops/index.md` com o nome novo.

**Executado.** O domínio `pinos` (`wyd-ops/src/wyd_ops/gate/checks/pinos.py`) entrou no registro e roda
no `gate fast`. Medição de 2026-11-30: **59** referências de action e **18** de imagem, **0** reprovadas
— eram 60/18 quando a fase entrou; o `setup-python` do job levou a 61 e a remoção do job, nesta
revisão, levou de volta a 59. O `gate-docs` roda a regra dentro do `gate full`. O script de shell foi
apagado no mesmo conjunto de mudanças. Testes de fixture cobrem action por tag, `FROM` sem
digest, imagem de workflow sem digest, action local e alias de estágio.

## 5. Fases de migração para o CLI

Regra geral de todas as fases: **um script por PR**, o `.mjs`/`.sh` antigo apagado no mesmo PR (nada de
dois donos), paridade provada antes do merge, `metricas.md` §2 atualizado na mesma entrega e `gate fast`
verde — nenhuma citação morta no gate `caminhos`.

### 5.1 Fase 1 — `wyd-ops pr metadata`

O menor dos três candidatos Node e o único deles sem teste hoje. Ganha teste de tabela para as três
regras puras (prefixo → área, linhas do diff → tamanho, `Closes #N` → milestone) e pydantic para a
configuração de rótulos, que hoje é uma lista solta no meio do script.

**Paridade:** rodar o comando em `--dry-run` no PR que o motivou e comparar a saída com a do `.mjs`.
**DoD:** job `metadados` do `issue-status.yml` chamando o CLI; `.mjs` removido; teste novo em
`wyd-ops/tests/` cobrindo as três regras e o caminho "milestone já definido à mão não é sobrescrito".

**Executado em 2026-11-30.** `wyd-ops pr metadata` (`wyd-ops/src/wyd_ops/pr/metadata.py`) substituiu o
`.mjs` no job `metadados`, com `--dry-run` que só lê. Paridade medida no PR #247 (1 arquivo, 2 linhas,
`area/ops` e `size/XS` já presentes): a linha do CLI e a do script saíram idênticas, trocado só o nome
do agente. `wyd-ops/tests/pr/test_metadata.py` cobre as três regras puras, a precedência do marco e o caminho
de `executar`: `--dry-run` pagina o diff e não escreve nada, e `422` de rótulo já existente não
interrompe a escrita.

### 5.2 Fase 2 — `wyd-ops issue status`

O estado da issue é contrato (o board espelha a label), então a ordem é **teste primeiro**: as regras
puras (`currentState`, `canAdvance`, `isSelfEvent`, `nextLabelSet`, `planUnlabeled`) são portadas com a
tabela de casos que `tests/node/sync-issue-status.test.mjs` já prova, e só depois a troca atômica e
o espelho no Project. `urllib` para a API e GraphQL, sem dependência nova.

**Paridade:** `workflow_dispatch` num PR e numa issue de teste, comparando labels e `Status` antes e
depois; o eco `github-actions[bot]` continua ignorado.
**DoD:** teste Python com a mesma cobertura de casos; `sync-issue-status.mjs` e seu teste Node removidos
no mesmo PR; `docs/github-mapping.md` §2.2 e `ADR-OPS-0009` com o comando novo.

**Executado em 2026-11-30.** `wyd-ops issue status` (`wyd-ops/src/wyd_ops/issue/status.py`, com o cliente
REST/GraphQL em `wyd-ops/src/wyd_ops/github.py`) substituiu o `.mjs` no job `sincronizar`; o `.mjs` e o
teste Node foram apagados na mesma entrega. Paridade medida com `workflow_dispatch` sobre a issue aberta
#217 (`estado/proposta`) e a fechada #111 (`estado/em-revisao`), sem `PROJECT_TOKEN`: as duas linhas de
saída — decisão da label e aviso do espelho — saíram idênticas; o caminho de escrita não foi executado
para não mudar issue real, e quem o declara é o `--dry-run`
(`#217: estado/proposta → estado/aceita (troca atômica, --dry-run)`).
`wyd-ops/tests/issue/test_status.py` porta os casos do teste Node — o do eco do `unlabeled` virou o
teste do caminho real do evento, que também prova uma leitura só por evento — e acrescenta os do CLI:
`--dry-run` sem chamada, não regressão de `em-revisao`, retomada ao reabrir e aviso sem
`PROJECT_TOKEN`. **Divergência para o dono:** o §5 do
`ADR-OPS-0010` dava a API do GitHub ao Node; a fase 2 a levou para o Python, e o ADR registra a data.

### 5.3 Fase 3 — recusada por critério não atendido: relatório do run (`notificacao/*.mjs`)

Era a fase 3 da aprovação original. **Recusada por critério não atendido:** o critério que a aprovação já
trazia era **custo no job**, e a medição de 2026-11-30 respondeu contra — o caminho novo custaria mais no
runner para entregar saída idêntica:

| Medição | Valor |
|---|---|
| job `notificar resultado` no run `46422300760` | **10 s** de parede |
| job `pinos` (então no `ci.yml`), que fazia o mesmo setup (`setup-python` + uv + `uv sync --frozen` + um domínio) | **18 s** |

O job de aviso roda com `if: always()` no fim de **todo** run e não tem Python hoje; acrescentar o
ambiente custa mais que o próprio job, para entregar **exatamente o mesmo aviso** — o critério de sucesso
é saída idêntica, ou seja, o time não vê mudança alguma. E o modo de falha é o pior de todos: a migração
erra justamente no run que falhou, quando o aviso mais importa. Consistência de linguagem não paga isso.

**Reabre se** o modelo do relatório passar a ser consumido pelo Python do gate (aí há reuso real), ou se
uma medição no runner mostrar acréscimo de no máximo ~5 s no job com cache quente — e, nesse caso, com a
paridade abaixo antes do merge:

```bash
node wyd-ops/scripts/notificacao/cli.mjs --run <id> --repo lucascantarelli/wyd --dry-run > /tmp/antes.md
uv run --project wyd-ops wyd-ops notify report --run <id> --repo lucascantarelli/wyd --dry-run > /tmp/depois.md
diff /tmp/antes.md /tmp/depois.md
```

Diferença de rótulo é decisão registrada; diferença de número é regressão.

### 5.4 Fase 4 — fora da fila: marco de release (`fechar-milestone.sh`)

Era a fase 4 da aprovação original. Fica **fora da fila** porque roda **uma vez por release**, e o que
faz é uma regex de
`vX.Y.Z[-rc.N]`, o fechamento do marco e a abertura do minor seguinte — três chamadas de `gh` e
aritmética de string que o `bash` resolve em 57 linhas. O ganho seria de estilo, num caminho que executa
poucas vezes e cujo erro o próprio job de release denuncia na hora. Fica em shell.

**Reabre se** a política de versão ganhar patch, linha mantida ou `-rc` com numeração nova — aí a
aritmética deixa de caber em três linhas e um teste de SemVer em Python passa a pagar.

## 6. O que esta proposta não faz

- **Não tem fase em fila.** A 0, a 1 e a 2 entraram; a 3 foi recusada por critério não atendido e reabre se o
  modelo do relatório passar a ser consumido pelo Python do gate ou se a medição no runner ficar em até
  ~5 s de acréscimo (§5.3); a 4 ficou fora da fila e reabre se a política de versão ganhar patch, linha
  mantida ou `-rc` com numeração nova (§5.4). Nada aqui promete uma fase seguinte.
- Não mexe em `db-prepare.sh`, `apply-series.sh`, `fechar-milestone.sh` nem no hook de `cargo fmt` — os
  quatro seguem em shell.
- Não muda a política de rótulos, a sequência de estados nem o formato do relatório.
- Não instala `httpx`/`requests`: a API é `gh` e o HTTP é `urllib`, como hoje.
- Não cria workflow novo nem job de segurança: o `pinos` da fase 0 é domínio do gate e o job existente
  passa a chamá-lo.
- Não promete ganho de tempo fora da fase 0: as fases 1 e 2 trocam linguagem, não segundos (§2).
