# G-08 — Loja de NPC e diálogo no fio

> Pergunta: "de onde vêm o catálogo e o preço da loja, e como a compra não furta o jogador?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-db` (catálogo)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-13`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-13`); sem código. A
loja é a torneira da economia: preço e estoque têm dono definido.

## 1. Escopo decidido

Tabela `game.npc_shop` com NPC, item, preço, estoque e reposição por timer; venda ao NPC pelo preço
base e compra por 50% do base; o texto do diálogo vem do conteúdo e o servidor envia a string;
validação de saldo no servidor com transação atômica; `MSG_Shop*` e `MSG_Dialog*` mapeados do legado.

## 2. Requisitos

### RF-SHP-001 — Catálogo por NPC
- **Entrada:** NPC e item.
- **Saída:** oferta com preço e estoque.
- **Aceitação:** só aparece o que a tabela declara para aquele NPC; item fora do catálogo não é
  comprável.

### RF-SHP-002 — Preço de compra e venda
- **Entrada:** item e operação.
- **Saída:** valor debitado ou creditado.
- **Aceitação:** compra custa o preço base; venda ao NPC paga 50% do base; o cálculo é único, no
  servidor, e o cliente não envia preço.

### RF-SHP-003 — Estoque e reposição
- **Entrada:** compra e timer de reposição.
- **Saída:** estoque reduzido e reposto.
- **Aceitação:** comprar reduz o estoque; estoque zerado recusa a compra; a reposição respeita o
  intervalo do conteúdo e nunca ultrapassa o máximo.

### RF-SHP-004 — Compra atômica
- **Entrada:** compra com saldo suficiente.
- **Saída:** ouro debitado e item entregue.
- **Aceitação:** débito e entrega acontecem na mesma transação; sem saldo, nada muda; duas compras
  simultâneas não deixam saldo negativo.

### RF-SHP-005 — Diálogo no conteúdo
- **Entrada:** interação com o NPC.
- **Saída:** texto enviado pelo servidor.
- **Aceitação:** o texto vive no conteúdo; o cliente só renderiza e não decide a árvore de diálogo.

### RNF-SHP-001 — Preço não vem do cliente
- **Critério:** o payload de compra carrega item e quantidade; qualquer preço enviado pelo cliente é
  ignorado.

## 3. Dados

`game.npc_shop` guarda NPC, item, preço, estoque e parâmetros de reposição. O texto do diálogo é
conteúdo versionado, não linha de banco. A migração nasce depois desta página.

## 4. Fio e payloads

`MSG_Shop*` e `MSG_Dialog*` do cliente 7662, com offsets do legado por ora. A validação por captura
entra quando a captura A1 existir.

## 5. Pendente de captura (`H`)

- Offsets e ordem dos `MSG_Shop*` e `MSG_Dialog*` no cliente 7662.
- Formato do texto de diálogo aceito pelo cliente.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-13`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de compra/venda com saldo, de estoque zerado e de concorrência.
