# G-18 — Ranking e cash shop

> Pergunta: "como o ranking é lido e como a moeda premium compra e entrega sem duplicar?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-portal` (BFF e páginas)
> Base: `planejamento-0.1.0/wyd-portal/lacunas.md` (`LAC-POR-10`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LAC-POR-10`); sem código.
O portal nunca escreve estado vivo do jogo: a compra vira pedido na fila de entrega.

## 1. Escopo decidido

Ranking com top N por recorte e cache de sessenta segundos; moeda premium comprada por provedor
externo; a entrega do que foi comprado sai por pedido drenado com idempotência; o estorno devolve
saldo; e as tabelas são `portal.shop_catalog`, `portal.shop_order` e `portal.premium_balance`.

## 2. Requisitos

### RF-POR-001 — Ranking por recorte
- **Entrada:** recorte (global, classe, guilda) e limite N.
- **Saída:** lista ordenada.
- **Aceitação:** o ranking lê visão de leitura, nunca tabela viva de jogo; o cache dura sessenta
  segundos; a ordem é estável em caso de empate.

### RF-POR-002 — Compra de moeda premium
- **Entrada:** pedido pago no provedor externo.
- **Saída:** saldo premium creditado.
- **Aceitação:** o crédito depende da confirmação do provedor; a mesma confirmação não credita duas
  vezes.

### RF-POR-003 — Catálogo da loja
- **Entrada:** catálogo.
- **Saída:** itens e preços exibidos.
- **Aceitação:** preço e disponibilidade vêm de `portal.shop_catalog`; item fora do catálogo não é
  comprável.

### RF-POR-004 — Pedido e entrega
- **Entrada:** compra com saldo premium.
- **Saída:** pedido registrado e item entregue no jogo.
- **Aceitação:** a compra debita o saldo e grava o pedido na mesma transação; a entrega é drenada
  pelo jogo com chave de idempotência; o portal não escreve no inventário.

### RF-POR-005 — Estorno
- **Entrada:** estorno solicitado.
- **Saída:** saldo devolvido e entrega cancelada.
- **Aceitação:** estorno só devolve o que ainda não foi entregue; entrega já aplicada não é revertida
  sem regra própria.

### RNF-POR-001 — Escopo por dono
- **Critério:** toda consulta e escrita do portal é escopada à pessoa autenticada; identificador
  vindo do cliente não é confiado.

## 3. Dados

`portal.shop_catalog` guarda o catálogo; `portal.shop_order` guarda o pedido com chave de
idempotência e estado; `portal.premium_balance` guarda o saldo. A migração nasce depois desta página.

## 4. Fio e payloads

A entrega usa a fila existente do jogo (`ops.delivery_queue`), não um canal novo. O portal não fala
com o cliente do jogo.

## 5. Pendente de captura (`H`)

- Nenhum item desta página depende da captura do cliente 7662.
- O provedor externo de pagamento é decisão de integração, não de regra.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-portal/lacunas.md`
  (`LAC-POR-10`) e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de crédito idempotente, de entrega por fila e de isolamento por pessoa.
