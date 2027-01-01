---
name: executar-issue
description: Executa uma issue do WYD de ponta a ponta — memória, skills, plano, código, teste, documentação, PR, CI/Slack, revisão, merge e status — sem sair do escopo. Use quando a issue tem DoD acordado e página dona aceita, ou quando o dono pedir "pega a issue N".
---

# Executar issue

Skill única de execução para qualquer sistema: o fluxo é o mesmo e muda apenas o dono do conteúdo,
que vem da página da issue.

A forja do projeto é o **GitHub** (issue, PR, run, board). Trocar de forja é decisão do dono, não
ajuste de execução. O contrato de MCP, integração e prova é de `usar-ferramentas`: esta skill diz o
passo, aquela diz qual ferramenta prova.

## Tipo de issue → skill

Leia a issue, classifique pelo produto e carregue a linha correspondente. Uma principal por tarefa;
complementar só quando o risco existir de verdade.

| Tipo | Sinal na issue | Skill principal | Complementar quando |
|---|---|---|---|
| bug | comportamento errado, regressão | `escrever-codigo-<linguagem>` | `escrever-testes` (reprodução) e `revisar-codigo` |
| feature de sistema | RF/RN e página aceita | `escrever-codigo-<linguagem>` | `projetar-arquitetura` se cria fronteira |
| sistema novo | sem página, contrato ou roadmap | `planejar-sistema` | `projetar-arquitetura` |
| documentação | página, link, censo | `escrever-documentacao` | `revisar-documentacao` |
| auditoria | contagem e afirmação sem fonte | `auditar-planejamento` | `revisar-documentacao` |
| infra e CI | workflow, imagem, alerta | `escrever-infra` | `revisar-infra` |
| decisão estrutural | contrato, fronteira, ADR | `projetar-arquitetura` | `manter-adr` |
| dívida e refatoração | sem mudança de comportamento | `revisar-codigo` | `escrever-codigo-<linguagem>` |
| incidente | run vermelho, serviço fora | `revisar-infra` | `operar-ci-e-imagem` |
| teste e cobertura | prova ausente ou frágil | `escrever-testes` | `revisar-codigo` |

`<linguagem>` é `rust`, `python` ou `nextjs`, pelo diretório que a issue toca. Skill de sistema
(`escrever-migration`, `implementar-tick`, `implementar-rota-admin`…) entra depois, pelo roteador
`.agents/skills/README.md`, quando o artefato é daquele sistema.

## Quando usar

- Issue com DoD e página dona em `aceita`.
- Retomada de PR parado ou de issue em `estado/em-andamento`.

Não use para issue bloqueada por dado ou por decisão: nelas o produto é pergunta com recomendação,
não código.

## Pré-requisitos

- Memória lida (`usar-memoria`): o que já se sabe da issue, do sistema e do último PR.
- `AGENTS.md` §5 e §7 lidos; página da issue e página do arquivo/tabela abertas.
- `develop` atualizado e árvore limpa (`git status --short --branch`).
- `gh` autenticado; issue com **uma** label `estado/*` e cartão no Project `WYD 0.1.0`.

## Passos

0. **Leia a memória antes de tudo.** No MCP `freebuff-memory`, use `search_nodes` com o sistema e o
   número da issue e `open_nodes` com os nomes exatos que voltarem; `read_graph(observationLimit: 0)`
   é a visão barata do grafo. Memória é pista, não fonte: o que divergir da página, a página vence.
1. **Identifique a issue e o dono.** `gh issue view --json number,title,body,labels,state,milestone`
   e siga o link da página dona em `planejamento-0.1.0/<sistema>/docs/` (a pasta `docs/roadmap/` foi
   removida em 2026-12-14). Se a página não existe ou não está `aceita`, pare: planejar vem antes de codar.
2. **Carregue as skills da issue.** Leia o bloco `## Skills` da página (não a memória de quem
   executa). Carregue a `skill_principal` inteira antes do primeiro edit — em disco, o `<skill>/SKILL.md`
   apontado; cloud, `cloud_read_skill` com o nome exato. Some `skills_complementares` só quando a
   página declarar. Sempre carregue também `usar-memoria`, `pensar-em-etapas` e `usar-ferramentas`, e
   `revisar-entrega` antes do merge. A revisão profunda é uma só: `revisar-codigo` para diff de código,
   `revisar-documentacao` para página e `revisar-infra` para pipeline ou sinal. A skill de sistema que a
   página não nomeia chega pelo roteador `.agents/skills/README.md`, que diz qual serve à área da issue.
3. **Planeje com `freebuff-sequential-thinking`.** Use a ferramenta `sequentialthinking` em três a
 sete passos: escopo, dono do fato, prova do DoD, risco, ponto de parada. Use
   `isRevision`/`revisesThought` quando um passo anterior estiver errado e `branchFromThought` para
   comparar alternativas. O plano aprovado vai para o comentário da issue ou o PR; nada cita
   "pensamento 3" como evidência.
4. **Marque o estado.** Label `estado/em-andamento` na issue e cartão em `In Progress`. Comentário
   curto com o plano e o que ficou fora de escopo.
5. **Crie a branch** a partir de `develop`: `feat/<issue>-<slug>` ou `fix/...`. Nunca commit direto
   em `develop`; um assunto por commit. Para mais de um agente ou troca de branch sem `git stash`,
 crie um worktree conforme `usar-ferramentas` §Branch e worktree (exige árvore limpa ou stash).
6. **Implemente só o escopo.** Melhoria vista de passagem vira issue nova. Teste nasce na pasta
   prevista pelo sistema dono (`crates/<crate>/tests/`, `wyd-portal/tests/`, `crates/wyd-db/tests/`),
   nunca no root. Use `escrever-testes` para escolher o nível e escrever a prova.
7. **Atualize a documentação dona na mesma entrega** — página do item, dicionário gerado, censo do
   dashboard, `<sistema>/lacunas.md`. "Atualizo depois" é página divergente.
8. **Rode a verificação de documentação** antes de abrir PR: `make doc-build`. Falha é conserto na
   causa, não supressão de check.
9. **Abra o PR** com o corpo do template: resumo, issue, escopo, **skills carregadas, MCP usado,
   integrações tocadas e como foi verificado** (comando e saída, não adjetivo).
10. **Acompanhe o CI sem travar o terminal.** `gh pr checks` pontual; `--watch` estoura o limite.
    O run termina no job `notificar resultado`, que usa a action `resultado` e o secret
    `SLACK_CI_WEBHOOK`: leia a mensagem do canal pela integração Slack quando o run fechar, em vez de
    assumir que verde no `gh` é a mesma coisa. Sem mensagem no canal, a notificação falhou — registre
    antes de seguir. Falha de check: abra o log do job que falhou e reproduza local; não reexecute às
    cegas.
11. **Revise antes de mergear.** Carregue `revisar-entrega` e, conforme o diff, `revisar-codigo`,
    `revisar-documentacao` ou `revisar-infra`: escopo, segredo, evidência, teste, doc. Squash merge só
    com `mergeStateStatus = CLEAN`; nunca force-push.
12. **Feche o ciclo.** `make doc-build` na `develop` atualizada; comentário na issue com evidência
    (commit, checks, build); label `estado/em-revisao` quando depende de teste do dono, senão `Done`;
    cartão na coluna certa. **Por último, atualize a memória** (`freebuff-memory`, `add_observations`):
    issue, PR, commit, o que ficou aberto e o próximo passo.

## Como verificar

<!-- prova-por-item: execucao-issue -->
| Critério | Norma dona | Prova |
|---|---|---|
| memória lida e atualizada | `AGENTS.md` §7 | `.agents/skills/comuns/usar-memoria/SKILL.md` |
| skills certas carregadas | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3 | `.agents/skills/README.md` |
| revisão profunda feita | `.agents/skills/comuns/revisar-codigo/SKILL.md` §Eixo de segurança — prova por item | `.agents/skills/comuns/revisar-codigo/SKILL.md` |
| código compila e passa | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §5 | `make doc-build` |
| teste no lugar certo | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.3 | caminho do teste no diff |
| checks verdes | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §7 | `gh pr checks` |
| merge feito | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §4 | `git log --oneline -1` |
| build estrito da documentação | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §2 | `make doc-build` |
| issue coerente | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §2 | `gh issue view` |
| branch e commits no padrão | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §3 | `git log --oneline develop..HEAD` |
| issue classificada | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §2 | `gh issue view` |
| série de migration íntegra | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3 | `crates/wyd-db/tests/contrato/` |
| árvore limpa | `AGENTS.md` §7 | `git status --short --branch` |

## Quando parar e perguntar

- A execução exige mudar schema, fronteira, nomenclatura, forja ou escopo → proposta com
  alternativas e label `estado/aguardando-decisao`.
- O resultado depende de teste no cliente/servidor → `estado/em-revisao` e roteiro passo a passo;
  não declare "validado" o que você não rodou.
- O dado necessário não existe medido → `estado/bloqueada` com o motivo, nunca com número inventado.
- O CI falhou por motivo externo (serviço, runner, cota) → registre o run e pare; não mascare.

## Armadilhas

- **Push direto em `develop`**, commit sem PR ou merge com check pendente.
- **Executar sem ler a memória** e repetir investigação já feita — ou pior, contradizer a página.
- **Terminar sem atualizar a memória**: a próxima sessão recomeça do zero.
- **Teste fora da pasta prevista** e teste no root — erro recorrente e cobrado.
- **Marcar como concluído** o que só foi compilado: diga o que verificou e o que não.
- **`--watch` no `gh pr checks`** e polling em laço apertado.
- **`PROJECT_TOKEN` ausente** no workflow: o board não se atualiza sozinho; conferir o cartão faz
  parte de fechar a issue.
