# Padrões de engenharia — processo, issue, branch, versão e entrega

> Pergunta: "quais padrões de processo e engenharia o projeto aplica hoje, qual arquivo é dono de cada um e o que ainda está em decisão?"
> Público: Desenvolvimento, operação, arquitetura, QA e agentes
> Dono: `wyd-ops` (processo); cada sistema é dono do critério técnico
> Base: `AGENTS.md` §7 e §9; `planejamento-0.1.0/wyd-ops/docs/github-mapping.md`; `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md`; `.github/pull_request_template.md`; `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`; `wyd-docs/docs/sistemas/wyd-docs/convencoes.md`; `wyd-docs/docs/sistemas/wyd-docs/guia-autor/index.md`; `wyd-docs/docs/sistemas/wyd-docs/revisao.md`
> Revisado em: 2026-12-01

**Estado:** proposto (2026-12-01)

Este é o documento único dos padrões de processo. Ele **aponta o dono** de cada regra; não copia
contagem, limiar, lista de label ou comando de gate. Onde o projeto ainda não decidiu, o item está
marcado como decisão aberta e ligado ao questionário
`planejamento-0.1.0/wyd-ops/docs/planos/organizacao-da-documentacao.md`.

## 1. Como ler

| Padrão | Fonte que aplica hoje | Observação |
|---|---|---|
| forma da issue/fatia, DoD, skills e evidência | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` | dono da lista fechada de skills |
| título, labels, branch, PR e milestone | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` | convenção de nomes e transição de estado |
| corpo e checklist do PR/MR | `.github/pull_request_template.md` | um PR por issue |
| versionamento e release | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §13 | SemVer e tag |
| testes | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` | cada sistema tem seu plano |
| documentação | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md`, `guia-autor/index.md` e `revisao.md` | forma, processo e veredito |
| observabilidade | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` | F4 ainda pendente |
| vínculo skill → issue | `planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md` §2.2 | 14 issues de revisão |

## 2. Issue

O formulário de entrada é um dos quatro de `.github/ISSUE_TEMPLATE/`; a página `WYD*.md` é a
especificação quando existe. Campos obrigatórios e a forma do DoD são de
`template-de-issue.md` §2. Skill fora da lista fechada reprova o gate.

Regras que valem para qualquer issue:

- uma issue, um assunto; escopo que não cabe em um diff revisável é dividido antes de começar;
- `skill_principal` é a skill que executa o trabalho; `skills_complementares` é opcional e usa a
  mesma lista;
- o título segue `[<tipo>] <sistema>: <resumo>`, com `repositório` quando não há sistema;
- a issue de rastreabilidade de uma skill declara a própria skill como principal e aponta o arquivo
  `SKILL.md` e o caso de aceitação da §5.1 do inventário;
- a evidência de fechamento é comando/saída, arquivo ou link de run — não “funciona”.

## 3. Branch

Fonte: `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §3.

| Tipo | Formato |
|---|---|
| implementação | `feat/<sistema>-<id>-<slug>` |
| documentação | `docs/<sistema>-<id>-<slug>` |
| defeito | `fix/<sistema>-<id>-<slug>` |

A branch nasce de `develop`; o PR volta para `develop`. `main` é release. Não há branch de longa
duração por pessoa.

## 4. Commit, PR e MR

Fonte: `github-mapping.md` §4 e `.github/pull_request_template.md`.

- Um PR por issue; o título repete o da issue.
- O corpo usa o template: resumo, contexto/escopo, tipo, skills/MCP/integrações, prova, impacto,
  segurança/dados, CI/deploy/rollback, documentação, métricas e checklist.
- O diff contém só o escopo; mudança de passagem vira issue nova.
- O merge é squash; checks obrigatórios verdes; sem force-push em branch compartilhada.
- O PR registra skill principal, complementares, MCP e integrações realmente usados.
- Commit e push exigem pedido explícito do dono; análise não autoriza escrita.

## 5. Labels

Fonte: `github-mapping.md` §2 e §2.1; catálogo aplicado por `.github/workflows/labels.yml` e pelo CLI
de metadados de PR.

| Namespace | Uso | Estado hoje |
|---|---|---|
| `area/<sistema>` | dono do trabalho | em uso; `area/wyd-ops` é a área destas skills |
| `estado/<...>` | uma única label de estado | em uso; issue nova nasce `estado/proposta` |
| `fase/<n>` | fase do plano | em uso |
| `risco/<...>` | risco declarado | em uso quando aplicável |
| `size/<...>` | tamanho do PR | aplicado pelo CI |
| `enhancement`, `documentation`, `bug` | tipo padrão do GitHub | `enhancement` é o default do formulário de tarefa |

Não crie `tipo/*` nem novo namespace para “resolver” uma issue: o namespace vigente é o da tabela.
Label nova é ato explícito; o catálogo e o repositório são conferidos por `labels drift`.

## 6. Milestones

Fonte: `github-mapping.md` §5; milestones reais consultados em 2026-12-01.

- `M0`–`M5` são os marcos do projeto; `M<n> — <nome>` é o formato.
- `F1`–`F7` são milestones do plano do `wyd-db`; não são marcos gerais.
- As 14 issues de skill desta entrega usam `M4 — 1.0.0`, porque são critérios de qualidade que
  precisam estar fechados antes do release; o dono confirmou o marco em 2026-12-01 (`Q-PROC-3` = A).
- Issue sem milestone continua válida quando o trabalho não pertence a um marco; não invente
  milestone para preencher campo.

## 7. Épico e subtarefa

Fonte: `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §5; `.github/ISSUE_TEMPLATE/planejamento.yml`
e `tarefa.yml`. Decidido pelo dono em 2026-12-01 (`Q-PROC-1` = A).

- O épico entra pelo formulário de planejamento (`planejamento.yml`); não há quinto formulário.
- A subtarefa é uma issue de `tarefa.yml` com DoD próprio, filha do épico; a relação pai/filha é
  registrada no GitHub (`--parent`), não em campo de texto.
- O épico carrega escopo e critério de saída; `skill_principal`, evidência e DoD de execução ficam na
  subtarefa, para não repetir o padrão de issue.
- Trabalho que não cabe em um diff revisável é dividido em subtarefas antes de começar (§2).

## 8. Versionamento e release

Fonte: `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §13.

- SemVer: `vX.Y.Z` para release e `vX.Y.Z-rc.N` para candidato; `0.y.z` até `0.1.0`.
- A tag é anotada, nasce em `main` e é a fonte da versão; não há `VERSION` nem workspace.
- `release.yml` valida a tag, gera notas com `gh release create --generate-notes`, assina o manifesto
  e fecha o milestone da versão; `-rc.N` não fecha marco.
- Imagem de release entra quando a primeira tag `v*` existir; `:sha`/`:dev` acompanham `develop`.
- Changelog segue a entrada modelo de `devops/index.md` §13.1.

## 9. Testes

Fonte: `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md`; cada sistema tem
`plano-de-testes.md` como dono dos alvos, do dado, do isolamento e do comando.

- Pirâmide e níveis, cobertura, E2E e anti-padrões são do plano transversal; não se copia o limiar
  para esta página.
- Teste nasce na pasta prevista pelo sistema; teste no root não é aceito.
- Fixture/factory é centralizada; sem ID mágico, `sleep` como sincronização ou estado global.
- `escrever-testes` escolhe o nível e escreve a prova; `revisar-codigo` revisa o teste no diff; `make doc-build` é o fechamento.

## 10. Documentação

Fonte: `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` (forma), `guia-autor/index.md` (processo) e
`revisao.md` (veredito).

- Toda página publicada usa o cabeçalho e a linha de estado da convenção.
- O fato tem um dono; página comum aponta o dono e não copia número/limiar.
- Página nova precisa ser alcançável pelo mapa/índice; link relativo quebrado e âncora morta
  reprovam.
- `revisar-documentacao` faz a revisão; `make doc-build` fecha o site.

## 11. Observabilidade

Fonte: `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`; requisitos em
`planejamento-0.1.0/wyd-ops/docs/specs/requisitos.md`. Decidido pelo dono em 2026-12-01
(`Q-PROC-2` = A): baseline transversal mínimo, com o detalhe técnico no F4 e no plano de cada sistema.

| Elemento | O que a página comum exige | Onde fica o detalhe |
|---|---|---|
| log | registro estruturado, com serviço e correlação por requisição | plano do sistema |
| métrica | série com nome e unidade estáveis, exposta pelo serviço | `LAC-POR-06` e F4 |
| trace | identificador que liga entrada, efeito e saída | plano do sistema |
| alerta | todo alerta declara dono e ação | F4 de `wyd-ops` |
| dono | cada serviço nomeia quem responde pelo sinal | `planejamento-0.1.0/wyd-ops/docs/specs/requisitos.md` |

- O CI já tem sinal de duração/falha e notificação; o contrato completo por serviço é do F4.
- Esta página não fixa limiar, janela nem ferramenta; o padrão técnico continua com o dono do sistema.
- `revisar-infra` usa a tabela como critério mínimo de revisão.

## 12. Skills e issues

A revisão foi consolidada em quatro donos em 2026-12-01 (`Q-SKILL-3`): `revisar-codigo`,
`revisar-documentacao`, `revisar-infra` e `revisar-entrega`. As issues de rastreabilidade criadas em
2026-12-01 e o destino de cada uma depois da consolidação são de
`planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md` §2.2; esta página não
duplica os links das issues.

Cada issue aponta para:

- o `SKILL.md` em `.agents/skills/comuns/<skill>/SKILL.md`;
- o caso de aceitação correspondente na §5.1 do inventário;
- o DoD de `make doc-build`, vínculo no inventário e evidência de fechamento.

## 13. Decisões de processo

| ID | Pergunta | Decisão | Onde está refletida |
|---|---|---|---|
| `Q-PROC-1` | épico/subtarefa usa os formulários atuais ou um formulário novo? | **A, 2026-12-01:** `planejamento.yml` para o épico e `tarefa.yml` filha com DoD próprio, sem formulário novo | §7 |
| `Q-PROC-2` | observabilidade é transversal, por sistema ou dentro do F4? | **A, 2026-12-01:** baseline transversal mínimo; detalhe no F4 e no plano do sistema | §11 |
| `Q-PROC-3` | issue de processo entra em `M4` ou fica sem milestone? | **A, 2026-12-01:** mantém `M4 — 1.0.0` | §6 |

Nenhuma decisão de processo desta página está aberta. Pergunta nova continua no questionário
`planejamento-0.1.0/wyd-ops/docs/planos/organizacao-da-documentacao.md` §3, que guarda as opções e o
registro da escolha.
