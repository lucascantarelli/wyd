# Contribuir com a documentação

Cada página pertence a um sistema. Você escreve em `wyd-docs/docs/sistemas/<sistema>/`; o site
publica essa árvore com o **Zensical**, a partir de `wyd-docs/zensical.toml`. Corrigir texto no HTML
gerado ou no `.build` é trabalho perdido: o próximo build sobrescreve.

> [!TIP] A regra está escrita, não aqui
> As três normas do `wyd-docs` valem como regra desde 2026-11-19 (`V`): forma da página em
> [convenções](../sistemas/wyd-docs/convencoes.md), processo de autoria em
> [guia do autor](../sistemas/wyd-docs/guia-autor/index.md) e veredito em
> [revisão](../sistemas/wyd-docs/revisao.md). Esta página só diz onde cada pergunta é respondida.

## O caminho, em seis passos

1. Leia `AGENTS.md` — hierarquia de fontes, invariantes e o que exige aprovação.
2. Leia o dashboard do sistema (`<sistema>-0.1.0.md`) e as lacunas dele.
3. Confirme que a página está prevista na árvore do plano diretor — o guia do autor explica o teto.
4. Escreva no sistema dono seguindo as convenções; use o [catálogo de exemplos](exemplos.md) quando
   precisar de aviso, aba, diagrama ou cartão.
5. Rode `make gate-fast` e `uv run --project wyd-ops wyd-ops docs build` — o build é estrito e
   reprova link quebrado —, como o guia do autor manda.
6. Abra o PR e peça revisão a quem não escreveu — o critério está em revisão.

## Onde cada pergunta é respondida

| Pergunta | Página dona |
|---|---|
| Que forma a página precisa ter: cabeçalho, estado, evidência, sintaxe, o que reprova? | [convenções](../sistemas/wyd-docs/convencoes.md) |
| Que recurso de escrita existe, com que sintaxe e quando usar cada um? | [exemplos](exemplos.md) |
| Como escrevo e entrego: teto, gate, PR, pedido de revisão? | [guia do autor](../sistemas/wyd-docs/guia-autor/index.md) |
| O que o revisor confere e quando a página fica `aceito`? | [revisão](../sistemas/wyd-docs/revisao.md) |
| Quais práticas valem para todo o projeto e qual é o dono de cada padrão? | [práticas de engenharia](praticas-de-engenharia.md) |
| Quais padrões de issue, branch, label, milestone, MR, versão, teste e observabilidade valem hoje? | [padrões de engenharia](padroes-de-engenharia.md) |
| O que é documentação comum e o que é específico de cada sistema? | [mapa da documentação](mapa-da-documentacao.md) |

## O que esta página não repete

Cabeçalho de cinco linhas, tabela de sintaxe, comando do gate e critério de revisão moram nas três
normas. Se a norma mudar, esta página continua certa: ela aponta, não copia.
