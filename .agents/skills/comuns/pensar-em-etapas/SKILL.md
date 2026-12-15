---
name: pensar-em-etapas
description: Decompõe trabalho com várias etapas dependentes usando o MCP freebuff-sequential-thinking, com revisão e ramificação explícitas, e converte o plano em comentário/PR. Use em issue de vários arquivos, decisão com trade-off ou investigação de causa desconhecida.
---

# Pensar em etapas

O MCP `freebuff-sequential-thinking` é um caderno de raciocínio revisável: um passo por chamada, com
número, estimativa de total, revisão de passo anterior e ramificação de alternativa. Ele organiza a
decisão; não é evidência e não substitui documento.

## Quando usar

- Trabalho com três ou mais etapas dependentes (executar issue, fechar fatia, mexer em workflow).
- Escopo que ainda não está claro ou causa de falha desconhecida.
- Decisão com trade-off em que voltar atrás no meio é provável.

Não use para tarefa de um passo: chamada de MCP sem revisão real é cerimônia.

## Pré-requisitos

- `search_mcp_tools` confirma `freebuff-sequential-thinking`; a ferramenta é `sequentialthinking`.
- Objetivo escrito em uma frase e prova esperada já identificada.
- Se o servidor não aparecer, faça os mesmos passos como lista numerada no PR e registre que o MCP
 não estava disponível.

## Passos

1. **Estime o total.** `totalThoughts` é estimativa inicial; ajuste para cima ou para baixo. Passar do
   total estimado é normal.
2. **Um passo, uma decisão.** `thought` curto: o que se sabe, o que se decide e o que isso muda.
   Não repita o problema inteiro em cada passo.
3. **Revise em vez de reescrever a história.** Passo errado: `isRevision: true` +
   `revisesThought: <n>`. A sessão seguinte entende a correção; um texto novo esconde o erro.
4. **Ramine alternativa.** `branchFromThought` + `branchId` para comparar dois caminhos sem apagar a
   linha principal. Escolha com critério explícito (escopo, custo, prova).
5. **Feche com prova.** O último passo diz qual comando ou arquivo prova a decisão;
   `nextThoughtNeeded: false` só quando isso existir.
6. **Escreva o resultado fora do MCP.** Plano aprovado vai para o comentário da issue, o PR ou a página
   dona. Nada em `planejamento-0.1.0/` cita "pensamento 3" como evidência.

## Sequência típica de uma issue

1. Escopo: o que a issue entrega e o que fica fora, lido da página.
2. Dono: qual documento guarda o fato que a mudança toca.
3. Skills: qual `<skill>/SKILL.md` ler inteiro antes do primeiro edit.
4. Prova: qual comando fecha o DoD.
5. Risco: o que pode quebrar em outro sistema.
6. Revisão: se o passo 2 estava errado, `isRevision` + `revisesThought: 2`.

## Como verificar

| Alegação | Prova |
|---|---|
| plano existe e é revisável | sequência de `sequentialthinking` com números e revisões |
| plano virou artefato | comentário da issue, corpo do PR ou página dona com as etapas |
| decisão tem prova | último passo nomeia comando/arquivo e ele foi executado |
| alternativa considerada | `branchFromThought`/`branchId` quando havia trade-off |

## Quando parar e perguntar

- A decisão é do dono (arquitetura, escopo, nomenclatura, custo): pare no passo que identificou isso.
- O plano depende de dado que não existe medido: vira lacuna, não passo inventado.

## Armadilhas

- **Usar o MCP para reescrever o pedido** em dez passos sem decidir nada.
- **Guardar o plano só no histórico** e não no comentário/PR.
- **Tratar pensamento como evidência** em documento de planejamento.
- **Ramo aberto sem escolha** — duas alternativas vivas confundem a execução.
