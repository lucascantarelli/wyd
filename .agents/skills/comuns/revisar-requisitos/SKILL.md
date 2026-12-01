---
name: revisar-requisitos
description: Verifica se uma issue ou entrega do WYD tem requisito, escopo, dependência e DoD rastreáveis até página, código e teste, e aponta o que está sem dono. Use ao abrir issue, revisar proposta de fatia ou antes de executar trabalho com requisito vago.
---

# Revisar requisitos

Requisito bom é observável e tem dono. "Melhorar", "otimizar" e "suportar" sem critério não são
requisitos.

## Quando usar

- Issue nova, fatia ou proposta de sistema.
- DoD que não conversa com o requisito.
- Dependência entre sistemas ou requisito duplicado.

## Quando não usar

- Bug com causa e correção já provadas.
- Decisão de arquitetura: use `avaliar-arquitetura-e-padroes` e ADR.

## Passos

1. Localize o requisito dono (`RF-*`, `RN-*`, `RNF-*`, página de sistema) e o ator.
2. Reescreva o pedido como comportamento observável: entrada, resultado, erro e limite.
3. Verifique rastreabilidade: requisito → página/issue → código → teste → evidência.
4. Liste dependências e o que bloqueia; diga o dono de cada uma.
5. Separe escopo de fora de escopo; mudança de passagem vira issue nova.
6. Confira se o DoD prova cada critério e se algum critério não tem teste possível hoje.
7. Entregue lacunas com pergunta e recomendação, não uma decisão inventada.

## Como verificar

| Alegação | Prova |
|---|---|
| o requisito existe | ID e página dona |
| o comportamento é observável | critério com entrada/saída/erro |
| a rastreabilidade fecha | tabela requisito → issue → teste/arquivo |
| a dependência é real | issue/decisão que a nomeia |
| o DoD cobre o requisito | cada critério com comando ou arquivo |

## Quando parar e perguntar

- O requisito não existe ou dois donos divergem.
- O comportamento exige decisão de produto/arquitetura.
- A dependência não tem issue ou dono.

## Armadilhas

- Inventar número ou critério para fechar a página.
- Confundir solução proposta com requisito.
- Aceitar DoD "funciona".
- Deixar dependência implícita no texto.
