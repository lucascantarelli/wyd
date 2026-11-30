# Mapeamento GitHub — labels, nomes e convenções

> Pergunta: "como nomear issue, branch, PR e label para que o projeto fique mapeado no GitHub?"
> Público: Desenvolvimento, operação e agentes
> Dono: `wyd-ops`
> Base: `.github/ISSUE_TEMPLATE/*`; `proposta-gestao-github-e-ambientes.md`; `AGENTS.md` §7, §9
> Revisado em: 2026-11-26

**Estado:** aceito (2026-11-26). Convenção de nomes; a transição automática de estado está em
§2.2. O board e o inventário de 121 issues foram medidos em 2026-11-26; novas issues, labels ou views continuam
ato explícito e não são criadas por esta página.

## 0. Estado medido do repositório (2026-11-26)

Leitura somente de `lucascantarelli/wyd` pela integração GitHub: branch padrão `develop`, `has_issues`
verdadeiro, as **40 issues** `WYDDB-001`–`040` e milestones existentes, incluindo `F7 — migrations e
evolução` (milestone 13). O repositório é público e tem `develop` como base de merge.

**Atualização de 2026-11-26 — `OPS-05` fechada:** naquela data o repositório tinha **121 issues abertas** — as 40
`WYDDB`, as **61 fatias** (#129–#189), **10 lacunas** (#190–#199) e as **10 `ADM`** (#208–#217) —, e as
labels `estado/proposta`, `estado/aceita` e `fase/1`–`fase/6` estão em uso. O board `WYD 1.0.0` nº 10
tem os **121 itens**, 5 views e os campos `Sistema`, `Status`, `Fase`, `Prioridade` e `Marco`
preenchidos; a publicação original saiu no PR [#128](https://github.com/lucascantarelli/wyd/pull/128),
sem merge, e a consolidação documental foi integrada em `develop` pelos PRs #205–#207.

## 1. Título de issue

Formato: `[<tipo>] <sistema>: <resumo curto>`.

- Tipos: `planejamento`, `decisão`, `tarefa`, `defeito`.
- Sistema: um dos 13 (`wyd-protocol`, `wyd-net`, …, `wyd-ops`) ou `repositório`.
- Exemplo: `[tarefa] wyd-net: WYDNET-001 baseline do crate`.

## 2. Labels (namespaces)

- `area/<nome>` — dono do trabalho. **Em uso** no repositório; substitui o `sistema/<nome>` que esta
  página prescrevia antes da decisão de 2026-11-25 (§2.1).
- `tipo/<planejamento|decisao|tarefa|defeito>` — previsto; **não existe** no repositório hoje.
- `fase/<1..7>` ou `fatia/F0..`.
- `estado/<proposta|aceita|em-andamento|em-revisao|bloqueada|aguardando-decisao>` — no máximo uma; a sequência está em §2.2.
- `prioridade/P1|P2|P3`.
- `marco/M0..M5`.

## 2.1 Decisão — namespace de label (2026-11-25, revisada em 2026-11-30)

A leitura do repositório em 2026-11-25 encontrou em uso `area/<sistema>` (por exemplo `area/wyd-db`) e
`estado/bloqueada`; `sistema/<nome>` e `tipo/<nome>` **não existiam**. **Decisão do dono em 2026-11-25:
manter `area/*` e ajustar este mapping**, em vez de renomear labels e reetiquetar as 40 issues. As 61
páginas por fatia de `OPS-05` nascem com `area/<sistema>`; `tipo/*` pode ser criado no mesmo ato, sem
renomear o que já existe.

**Decisão de 2026-11-30: as cinco áreas que mapeiam 1:1 viraram `area/wyd-*`.** `area/db`, `area/ops`,
`area/portal`, `area/launcher` e `area/cliente` — uma área por sistema e nada mais — viraram
`area/wyd-db`, `area/wyd-ops`, `area/wyd-portal`, `area/wyd-launcher` e `area/wyd-client`. Duas curtas
ficam, porque o nome curto diz melhor o que cobrem: `area/docs` (o site mais a raiz de
`planejamento-1.0.0/`, não só o sistema `wyd-docs`) e `area/ci` (`.github/`, e CI não é sistema). O
catálogo de `wyd-ops/src/wyd_ops/pr/metadata.py` fica com 15 áreas — as 13 de
`estrutura-de-pastas-e-modulos.md` §3, mais `area/ci` e `area/wyd-ops-signer`, o crate sem sistema
correspondente — e 27 prefixos. A medição de 2026-11-30 que sustentou a decisão: **0 issues**
carregavam as curtas, porque as 84 issues com `area/*` já usavam `area/wyd-*`; a renomeação não
reetiqueta issue nenhuma. As curtas renomeadas ainda existiam em PRs históricos — `area/ops` 5, `area/db`
2, `area/cliente` 2, `area/launcher` 1 —, e os **5 PRs** com `area/docs` e os **6** com `area/ci` não
mudam, porque o nome dessas labels continua o mesmo; `area/portal` não apareceu na medição.

**Reetiquetagem executada em 2026-11-30 (pedido do dono).** As 10 ocorrências estavam em **5 PRs
fechados** — #242, #243, #244, #247 e #248 —, cada um reetiquetado com `PUT /issues/{n}/labels` levando a
lista completa (curtas trocadas por `area/wyd-*`, o resto preservado; o GitHub devolve os rótulos em
outra ordem, então a conferência é por conjunto). Com as curtas fora dos PRs, a leitura de todos os 248
itens do repositório (issues + PRs) mostrou zero uso e as quatro labels — `area/ops`, `area/db`,
`area/cliente` e `area/launcher` — foram removidas; o catálogo do GitHub fica com **50 rótulos** e
nenhuma curta (`V`, 2026-11-30, `gh api`).

**`area/wyd-docs` aposentada em 2026-11-30 (pedido do dono).** Era a única duplicata que restava: o
nome longo convivia com `area/docs` para o mesmo escopo, e as quatro issues abertas #141–#144 (tarefas
`WYDDOC-F0`–`F3`) eram as únicas que o carregavam. As quatro foram reetiquetadas com
`PUT /issues/{n}/labels`, levando a lista completa — `fase/N` e `estado/proposta` preservados — e a label
`area/wyd-docs` foi removida depois da leitura dos 248 itens do repositório mostrar zero uso. O catálogo
fica com **49 rótulos** e `area/docs` passa a ser o único do escopo de documentação, como o catálogo de
`AREAS` já assumia (`V`, 2026-11-30, `gh api`). `area/wyd-ops-signer` continua sem label: nasce no
primeiro PR que tocar o crate, por `_garantir_label`.

**Cor e descrição (2026-11-30): o catálogo espelha as labels reais.** As `area/wyd-*` do repositório
foram criadas em bloco com `#1d76db` e a descrição `Sistema wyd-<sistema>`; o catálogo de `AREAS` em
`wyd-ops/src/wyd_ops/pr/metadata.py` usa esses valores nas áreas 1:1 e, nas duas exceções, `#1d76db` com
a descrição do que o prefixo cobre. A cor e a descrição do catálogo valem **só para label
recém-criada**: `_garantir_label` faz `POST /labels` e trata o `422` como "já existe" — e o `422` não atualiza cor nem descrição da label existente. Trocar
cor ou descrição de label já criada é `PATCH /labels/{nome}`, ato separado no GitHub e pendente de
pedido explícito; enquanto não acontecer, catálogo e repositório concordam porque o catálogo copia o
repositório, não o contrário. **Alinhamento executado em 2026-11-30 (pedido do dono).** A auditoria do mesmo dia mostrou a cópia
faltando nas duas exceções — `area/ci` estava `5319e7` e `area/docs` estava `0e8a16` com a descrição
`site MkDocs e planejamento publicado` —, então as duas foram alinhadas **ao catálogo** com
`PATCH /labels/{nome}`: `1d76db` em ambas, descrições `workflows, actions e scripts de CI` e `site MkDocs
e a raiz de planejamento-1.0.0/`. O GitHub é o lado que muda porque o catálogo é o que o teste
`ConvencaoDoGitHubTests` trava, com cor única e as duas exceções de descrição; copiar `5319e7` e
`0e8a16` para `AREAS` quebraria esse guarda. Hoje as 14 labels existentes concordam em cor e descrição
com `AREAS`; a única área sem label é `area/wyd-ops-signer`, que nasce por `_garantir_label` no primeiro
PR do crate (`V`, 2026-11-30, `gh api`).

**Conferência sob demanda: `wyd-ops labels drift`.** O gate não pega essa divergência — ele roda sem
rede e sem token —, então o CLI ganhou um comando que relê as 15 áreas e compara com o repositório em
quatro dimensões: cor, descrição, presença e uso. Cada divergência sai com nome, cor e descrição dos dois
lados e o uso medido, incluindo duas que o catálogo não cobre sozinho: label `area/*` no GitHub fora de
`AREAS` (resíduo de renomeação) e área do catálogo que nenhum item carrega. É **só leitura** — `GET
/labels` e `GET /issues?state=all`, paginados —, lista **todas** as divergências e sai `1` quando existe
pelo menos uma; nenhuma escrita é feita, e por isso não substitui o `PATCH` que alinha. Fica fora do
`gate fast` de propósito: um check que chama a API transformaria o ciclo curto em dependência de rede.
Quem roda a leitura é o `labels.yml` semanal (segunda, 07:30 UTC), com o `notificar resultado` dos
outros sinais — a conferência deixa de depender de alguém lembrar do comando.

**Resíduo medido no PR #249 (2026-11-30).** O job `metadados do PR` de `issue-status.yml` faz
checkout da branch padrão — `pull_request_target` não executa código de PR —, então enquanto a fase 1
vivia só no PR ele continuou rodando o `.mjs` antigo, que **recriou `area/ops`** neste PR
(`_garantir_label` cria a label que falta). A curta volta a ser removida quando o código novo estiver
em `develop`; até lá, o catálogo do GitHub tem uma curta a mais do que `AREAS` — a leitura do
`labels drift` mostra exatamente isso, e a remoção é ato depois do merge (`V`, 2026-11-30, run
`46535971794`).

## 2.2 Transição automática de estado (2026-11-26)

O workflow `.github/workflows/issue-status.yml` executa `wyd-ops issue status`
(`wyd-ops/src/wyd_ops/issue/status.py`) em eventos de issue e de PR. Labels são a fonte de verdade; o campo `Status` do Project `WYD 1.0.0`
(nº 10) é espelho e só é atualizado se o secret `PROJECT_TOKEN` existir (PAT com escopo `project`).

| Evento | Label aplicada | Status do Project |
|---|---|---|
| issue aberta | `estado/proposta` | Backlog |
| label `estado/aceita` | `estado/aceita` | Pronto |
| PR aberto/reaberto com `Closes #N` | `estado/em-andamento` | Em andamento |
| PR em `ready_for_review` | `estado/em-revisao` | Em revisão |
| PR fechado sem merge | `estado/aceita` | Pronto |
| PR mergeado ou issue fechada | mantém a última label | Done |
| issue reaberta | retoma a última label não lateral | status correspondente |
| `estado/bloqueada` / `estado/aguardando-decisao` | a label lateral | Bloqueado |
| remoção da última label de estado | `estado/proposta` | Backlog |
| mudança de label feita pelo próprio script | não reprocessa | não mexe |
| evento em issue fechada | não altera | Done |

Regras: no máximo uma label `estado/*`, aplicada em **uma** requisição `PUT /labels` (troca atômica);
o script não reprocessa evento de label que ele mesmo gerou (`github-actions[bot]`), não regride
`em-revisao` para `em-andamento` por evento repetido e decide sobre o estado lido da API, não sobre o
payload do evento; `pull_request_target` não faz checkout do código do PR; sem `PROJECT_TOKEN`, o
board fica manual e o log avisa. A sequência não tem label de entrega — `Done` é `Status` do Project —,
então issue fechada preserva a última label (no fluxo, `estado/em-revisao`) e mantém o `Status` em Done.
A decisão está em `ADR-OPS-0009`, regras 10–12; a prova é `node --test wyd-ops/tests/unitario/*.test.mjs`.

## 3. Branch

- `feat/<sistema>-<id>-<slug>` para implementação.
- `docs/<sistema>-<id>-<slug>` para documentação.
- `fix/<sistema>-<id>-<slug>` para defeito.
- Sempre a partir de `develop`; PR para `develop`. `main` é release.

## 4. Pull request

- Um PR por issue. Título repete o da issue.
- Corpo: contexto, entregável, DoD, evidência (saída de comando), arquivos alterados.
- Checklist do template em `.github/pull_request_template.md`.
- Gate do sistema e gate de docs verdes antes de abrir.

## 5. Milestones e Projects

- Milestones por marco (`M0`–`M5`), nomeados `M<n> — <nome>`.
- Project `WYD 1.0.0` nº 10 (121 itens, 5 views, dependências `blocked by`) conforme
  `proposta-gestao-github-e-ambientes.md` §10.3. O board foi montado em 2026-11-26; a criação de
  novas issues, labels ou views continua ato separado e exige aprovação.

## 6. O que esta página não cobre

- Criação efetiva de issues/labels/milestones/boards (requer aprovação do usuário).
- Segredos e deploy (ver `wyd-ops/docs/...`).

## 7. Inventário de issues planejadas (medido em 2026-11-26; recontado em 2026-11-29)

Em 2026-11-26, o repositório tinha **111 páginas de issue** planejadas e **121 issues** no GitHub. As
issues eram as **40** `WYDDB-nnn` do `wyd-db`, as **61** por fatia dos 11 sistemas abaixo, as **10**
`ADM-nn` do `wyd-admin` e as **10** de lacuna (#190–#199), cada uma com estado, dependência, DoD
observável e bloco de skills
(`skill_principal` + `skills_complementares`) na lista fechada do
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

| Sistema | Chave | Páginas |
|---|---:|---:|
| `wyd-bots` | `WYDBOT-F<n>` | 4 |
| `wyd-client` | `WYDCLI-F<n>` | 4 |
| `wyd-core` | `WYDCORE-F<n>` | 5 |
| `wyd-docs` | `WYDDOC-F<n>` | 4 |
| `wyd-launcher` | `WYDLCH-F<n>` | 4 |
| `wyd-net` | `WYDNET-F<n>` | 5 |
| `wyd-ops` | `WYDOPS-F<n>` | 6 |
| `wyd-portal` | `WYDPOR-F<n>` | 12 |
| `wyd-protocol` | `WYDPRT-F<n>` | 10 |
| `wyd-server` | `WYDSRV-F<n>` | 4 |
| `wyd-sim` | `WYDSIM-F<n>` | 4 |
| `wyd-admin` | `ADM-nn` | 10 |
| `wyd-db` | `WYDDB-nnn` | 40 |
| **Total** | — | **112** |

`crates/wyd-ops-signer` é um componente do `wyd-ops` (assinatura do manifesto do launcher), não um
14º sistema: não tem páginas de issue próprias; seu contrato e seu estado são citados no plano e nos
ADRs do `wyd-ops`.

A chave por fatia (`WYDBOT-F0`, `WYDPRT-0.1.0`) não antecipa número: `WYDDB-nnn` já é sequencial e
criado; os demais recebem o número na criação da issue. Das **112** páginas planejadas, **112** estão
no GitHub: as **40** `WYDDB`, as **62** fatias (#129–#189 e a #230, `WYDCLI-F3`) e as **10** `ADM-nn`
#208–#217. Além delas, **10** issues de lacuna (#190–#199) existem e não fazem parte do inventário de
fatias. Cada issue
criada nasceu com `area/<sistema>`, `estado/proposta` e `fase/<n>` (quando a página tem fase),
documento de origem com link para `develop`, `**Gate de verificação:**`, DoD observável e o bloco `## Skills`. O board
nº 10 tem os 121 itens, com `Sistema`, `Status`, `Fase`, `Prioridade` e `Marco` preenchidos.

**Atualização de 2026-11-29 (`V`).** O repositório tem **122 issues** — 117 abertas e 5 fechadas —, e o
inventário de páginas passou a **112**: a fatia `WYDCLI-F3` foi aberta como issue
[#230](https://github.com/lucascantarelli/wyd/issues/230) em 2026-11-27, depois do lote de 2026-11-26, e é
a 62ª fatia. O board continua com **121 itens**: a #230 é a única issue aberta fora dele. Importar issue no
board é ato separado do dono (`OPS-05`), não consequência da criação da issue.

## 8. Mapeamento determinístico issue → board (2026-11-26)

A importação usou somente labels, título e o sistema dono. Não há campo digitado à mão no board:

| Campo do board | Fonte | Regra aplicada |
|---|---|---|
| `Sistema` | label `area/<sistema>` | o valor depois de `area/`; 0 itens sem valor |
| `Status` | labels `estado/*` | `estado/bloqueada` ou `estado/aguardando-decisao` → `Bloqueado`; demais → `Backlog`; `Done` quando a issue fechar |
| `Fase` | sistema/issue | `OPS-04` (#198) → `5 — Operação`; as demais → `4 — Implementação`, inclusive as fatias de planejamento |
| `Prioridade` | bloqueio | bloqueada/aguardando decisão → `P1`; demais → `P2` |
| `Marco` | sistema | `wyd-db` → `M2`; `wyd-ops` → `M5`; os outros → `M3` |

O campo `Milestone` continua sendo o milestone de fase do GitHub, não o `Marco` do Project. A
prioridade P1/P2 acima é uma classificação operacional inicial, não uma promessa de prazo; o dono pode
ajustá-la sem mudar a página da fatia. O board é espelho: a página/issue continua dona do DoD e da
evidência.
