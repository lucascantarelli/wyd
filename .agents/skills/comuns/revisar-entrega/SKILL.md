---
name: revisar-entrega
description: Fecha a revisão de uma entrega do WYD antes do merge — escopo, DoD, evidência, documentação dona, segredo, CI/Slack, issue e board — e encaminha o diff para a revisão profunda certa. Use ao revisar PR próprio ou de outra pessoa, antes do squash merge e ao investigar check vermelho.
---

# Revisar entrega

Revisão de entrega é uma decisão de merge, não uma segunda opinião sobre código. Ela confere se o que foi
prometido está provado e se o repositório continua coerente; profundidade de código, documento e infra tem
skill própria, e esta as chama em vez de repetir o conteúdo delas.

## Quando usar

- Antes de mergear qualquer PR.
- Ao revisar PR de outra pessoa.
- Ao investigar check vermelho antes de mexer no código.
- Ao reabrir PR parado: o que mudou desde a última revisão.

## Quando não usar

- Revisar código em profundidade: `revisar-codigo`.
- Revisar página e link: `revisar-documentacao`.
- Revisar workflow, imagem ou sinal: `revisar-infra`.
- Executar a issue: `executar-issue`.

## Pré-requisitos

- PR aberto, com issue linkada e corpo do template preenchido.
- Diff completo lido (`gh pr diff <n>`), não só a lista de arquivos.
- Página dona da issue e o `## Fora de escopo` abertos.
- Checks e run acessíveis; canal do Slack disponível para o desfecho da notificação.

## Passos

1. **Confirme o tipo de trabalho e a skill profunda.** Código → `revisar-codigo`; documento →
   `revisar-documentacao`; pipeline/imagem/sinal → `revisar-infra`; decisão estrutural → `manter-adr`.
   Carregue só a que o diff exige. O contrato de ferramentas é de `usar-ferramentas`.
2. **Escopo e convenções.** Cada arquivo do diff serve à issue? Mudança de passagem vira issue nova.
   Arquivo de outro sistema pede justificativa no corpo do PR. Nome, pasta, branch e commit são
   conferidos na seção "Convenções — prova por item", não por impressão.
3. **DoD.** Cada item do `## DoD` tem prova no PR ou está declarado como não feito. Item sem prova não é
   "quase pronto".
4. **Fato e dono.** Número, regra, DDL, contagem e limiar aparecem em um único dono; repetir valor em
   outra página é defeito mesmo quando o valor está certo.
5. **Evidência.** Toda afirmação tem comando e saída, ou link de run/artefato. "Testei localmente" não é
   prova; "rodei X e a saída foi Y" é. Carga de skill e MCP usado entram no registro do PR.
6. **Teste.** Comportamento novo ou corrigido tem teste no nível certo, na pasta do sistema, e falha sem
   a correção. Prova frágil se resolve com `escrever-testes`, não com asserção enfraquecida.
7. **Documentação dona.** Página da issue, dashboard, dicionário, censo ou lacuna mudaram na mesma
   entrega quando o fato mudou? Documentação "depois" é dívida que a revisão cobra.
8. **Segredo.** Nenhum DSN, token, hash, senha ou PIN no diff, log, PR ou descrição. Valor de `.env` não
   é lido nem citado.
9. **CI e notificação.** `gh pr checks` sem `fail`/`pending`, log do job que falhou lido, e mensagem
   do canal conferida no fechamento do run. Check ignorado, `continue-on-error` novo ou teste desabilitado
   reprova.
10. **Issue e board.** Label `estado/*` coerente, comentário de evidência na issue e cartão na coluna
    certa. Merge só com `mergeStateStatus = CLEAN`; nada de force-push.
11. **Veredito explícito.** Comente o que falta com arquivo e linha, ou registre o que foi conferido e
    aprove. Revisão sem veredito não fecha a etapa.

## Convenções — prova por item

<!-- prova-por-item: convencoes -->
| Critério | Norma dona | Prova |
|---|---|---|
| nome e pasta do arquivo | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.4 | `git diff --name-only` e leitura contra a página |
| nada executável em `planejamento-0.1.0/` | `AGENTS.md` §5 | `git diff --name-only` e leitura da árvore |
| página com cabeçalho e estado | `wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Cabeçalho de página | `make doc-build` |
| título e corpo da issue | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §1 | `gh issue view` |
| título e corpo do PR | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §4 | `.github/pull_request_template.md` |
| branch | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §3 | `git branch --show-current` |
| commit | `.agents/skills/comuns/executar-issue/SKILL.md` §Passos | `git log --oneline develop..HEAD` e `LAC-SKILL-02` |
| label e milestone | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §2 | `gh issue view` |
| o build estrito concorda | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §2 | `make doc-build` |

Convenção sem norma escrita é observação, não bloqueio. Onde a norma e o check divergem, o achado é a
divergência: conserte a causa, não o check.

## Requisito e rastreabilidade — prova por item

<!-- prova-por-item: requisitos -->
| Critério | Norma dona | Prova |
|---|---|---|
| requisito existe | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §2 | `gh issue view` |
| comportamento observável | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §2 | `gh issue view` |
| rastreabilidade | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §2 | `planejamento-0.1.0/wyd-db/docs/specs/rastreabilidade.md` |
| dependência e bloqueio | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §4 | `gh issue view` |
| escopo e fora de escopo | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §2 | `git diff --stat` |
| DoD cobre o requisito | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §2 | `gh pr view` |
| sem critério testável | `planejamento-0.1.0/wyd-db/lacunas.md` §1 | `planejamento-0.1.0/wyd-db/lacunas.md` |

## Checklist por sistema

| Sistema | O que a revisão olha além do comum | Skill dona do critério |
|---|---|---|
| `wyd-db` | DDL, `GRANT`, série contígua, dicionário gerado, ciclo up/down/up | `revisar-schema`, `provar-schema` |
| `wyd-protocol` | opcode, layout de campo, evidência de captura | `escrever-spec-de-pacote`, `provar-contra-cliente` |
| `wyd-net` | enquadramento, backpressure, sessão e reconexão | `implementar-transporte` |
| `wyd-core` | regra pura, sem I/O, invariante nomeada | `implementar-regra-de-dominio` |
| `wyd-server` | tick sem I/O, fila de entrega, shutdown e `/ready` | `implementar-tick` |
| `wyd-admin` | papel mínimo, auditoria, resposta sem PII | `implementar-rota-admin` |
| `wyd-portal` | sessão, DTO mínimo, chamada server-side | `escrever-codigo-nextjs` |
| `wyd-launcher` | manifesto com hash medido, sem binário de terceiro | `atualizar-manifesto` |
| `wyd-client` | medida com procedência, layout provado pela estrutura | `medir-cliente`, `decodificar-binario` |
| `wyd-bots` | conta isolada, limite de taxa, relatório estável | `implementar-bot` |
| `wyd-sim` | seed fixa, entrada versionada, saída comparável | `implementar-simulacao` |
| `wyd-docs` | link, âncora, navegação, censo e página órfã | `publicar-pagina`, `revisar-documentacao` |
| `wyd-ops` | permissão mínima, action fixada, build de documentação, custo do plano gratuito | `revisar-infra`, `operar-ci-e-imagem` |

## Como verificar

| Alegação | Prova |
|---|---|
| diff dentro do escopo | `gh pr diff <n>` arquivo por arquivo contra `## Fora de escopo` |
| DoD cumprido | item por item, com comando ou artefato |
| teste cobre a mudança | teste no diff, na pasta do sistema, vermelho antes e verde depois |
| documentação em dia | página dona alterada no mesmo PR |
| sem segredo | busca no diff por nome de variável e padrão de chave |
| checks verdes | `gh pr checks` sem `fail`/`pending` |
| notificação entregue | mensagem do canal lida |
| build estrito verde | `make doc-build` na árvore revisada |

## Quando parar e perguntar

- O PR mistura dois assuntos: peça divisão em vez de revisar o pacote.
- A correção exige decisão de arquitetura, fronteira, nomenclatura ou escopo.
- A prova depende de ambiente que você não controla (cliente real, produção, runner).
- O merge exige push, deploy ou release que o pedido não autorizou.

## Armadilhas

- **Revisar só o título e o check verde.** O check prova o que o build/CI mede, não o escopo.
- **Aceitar `#[ignore]`, `continue-on-error` ou asserção enfraquecida** para destravar.
- **Aprovar sem veredito** e deixar o autor adivinhar o que falta.
- **Revisar depois do merge** — aí já é correção, não revisão.
- **Repetir o checklist de código** em vez de chamar `revisar-codigo`.
