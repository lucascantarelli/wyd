# G-08 — Loja de NPC e diálogo no fio

> Pergunta: "de onde vêm o catálogo e o preço da loja, e como a compra não furta o jogador?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-db` (catálogo)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-13`); `planejamento-0.1.0/wyd-db/lacunas.md` §9; `planejamento-0.1.0/checklist-aceite-donos.md` §3
> Revisado em: 2026-12-21

**Estado:** aceito (revisado em 2026-12-21). A decisão de 2026-12-06 (`LCORE-13`) fica **supersada
quanto à fonte de dados**: valem `content.npc_shop_item`, `content.item_catalog.base_price` e
`game.item_price` (override global por item). A mesma revisão separa **exibição** de **compra/venda**:
`merchant = 1` abre lista tipo 1 e compra/vende; `merchant = 19` abre lista tipo 3, só para exibição,
sem compra/venda (V no OpenWYD). `game.npc_shop`, preço por mercador, estoque por item e reposição por
timer ficam rejeitados. Sem código nesta rodada.

## 1. Escopo decidido

A oferta de cada NPC vem de `content.npc_shop_item` (V); o preço-base vem de
`content.item_catalog.base_price` (V) e `game.item_price` é somente override global por item, sem
`npc_id` (decisão de 2026-12-21; a forma atual da tabela em `0011` é anterior à decisão e será
remodelada em migração futura). Não há `game.npc_shop` nem estoque/reposição por timer no modelo
base (V na referência e no schema atual). A lista de loja é exibida para NPC com
`content.npc_definition.merchant IN (1, 19)`: `merchant = 1` abre lista tipo 1 e é o único que
compra/vende; `merchant = 19` abre lista tipo 3 apenas para exibição (V no OpenWYD). O texto do
diálogo vem do conteúdo e o servidor envia a string; validação de saldo no servidor com transação
atômica; `MSG_Shop*` e `MSG_Dialog*` mapeados de referência.

## 2. Requisitos

### RF-SHP-001 — Catálogo por NPC
- **Entrada:** NPC e item.
- **Saída:** oferta do slot (item, efeitos e quantidade do slot), sem preço nem estoque.
- **Aceitação:** só aparece o que `content.npc_shop_item` declara para aquele NPC. A lista de loja é
  servida para NPC com `content.npc_definition.merchant IN (1, 19)`: `merchant = 1` abre lista tipo 1;
  `merchant = 19` abre lista tipo 3, só para exibição, sem compra/venda (V no OpenWYD). Linha de
  `npc_shop_item` de outro NPC/monstro não é oferta de loja (V). Item fora do catálogo não é
  comprável; a curadoria das linhas sem catálogo ou com `base_price = 0` está registrada em
  `planejamento-0.1.0/wyd-db/lacunas.md` §9.

### RF-SHP-002 — Preço de compra e venda
- **Entrada:** item e operação.
- **Saída:** valor debitado ou creditado.
- **Aceitação:** a fonte é `content.item_catalog.base_price`; havendo linha em `game.item_price` para
  o `item_index`, ela é o override global (sem `npc_id`). Só `merchant = 1` compra e vende;
  `merchant = 19` não transaciona (V no OpenWYD). O cálculo é único, no servidor, e o cliente não
  envia preço. A fórmula de compra/venda ainda é `H`: a referência OpenWYD cobra o preço do
  catálogo/override na compra e deriva a venda (`price/4`, `/2` se `>10000`, `2/3` se `>5000`),
  enquanto o texto de 2026-12-06 dizia 50%; a captura/teste de `G-08` fecha a regra, sem mudar a
  fonte.

### RF-SHP-003 — Estoque e reposição (supersado em 2026-12-21)
- **Decisão:** não há estoque por item nem reposição por timer. `content.npc_shop_item.quantity` é a
  quantidade do slot (pilha), não saldo de loja (V); a compra não reduz a oferta do NPC (V no
  OpenWYD). `game.npc_shop` e o timer de reposição do texto de 2026-12-06 ficam rejeitados. Se
  estoque limitado for desejado depois, é regra de produto nova, com tabela própria e fora deste
  modelo.

### RF-SHP-004 — Compra atômica
- **Entrada:** compra com saldo suficiente.
- **Saída:** ouro debitado e item entregue.
- **Aceitação:** a compra só é aceita para NPC com `merchant = 1` (V no OpenWYD); débito e entrega
  acontecem na mesma transação; sem saldo, nada muda; duas compras simultâneas não deixam saldo
  negativo.

### RF-SHP-005 — Diálogo no conteúdo
- **Entrada:** interação com o NPC.
- **Saída:** texto enviado pelo servidor.
- **Aceitação:** o texto vive no conteúdo; o cliente só renderiza e não decide a árvore de diálogo.

### RNF-SHP-001 — Preço não vem do cliente
- **Critério:** o payload de compra carrega item e quantidade; qualquer preço enviado pelo cliente é
  ignorado.

## 3. Dados

`content.npc_shop_item` (PK `(npc_id, slot)`, slot 0..26, item, efeitos e quantidade) é a única fonte
da oferta por NPC (V); `content.npc_definition` é a fonte do NPC, da posição/gerador e do código
`merchant` (V; `1` exibe lista tipo 1 e compra/vende, `19` exibe lista tipo 3 só para exibição);
`content.item_catalog.base_price` é o preço-base (V); `game.item_price` é o override
global por `item_index` (decisão de 2026-12-21; a PK composta `(item_index, npc_id)` de `0011` será
substituída em migração futura, sem semear a tabela antes disso). O texto do diálogo é conteúdo
versionado, não linha de banco. A migração nasce depois desta página.

## 4. Fio e payloads

`MSG_Shop*` e `MSG_Dialog*` do cliente 7662, com offsets de referência por ora. Na referência,
`MSG_ShopList` leva `ShopType=1` para `merchant=1` e `ShopType=3` para `merchant=19`; `MSG_Buy` e
`MSG_Sell` só aceitam `merchant=1` (V no OpenWYD). A validação por captura entra quando a captura A1
existir.

## 5. Pendente de captura (`H`)

- Fórmula de compra/venda (referência OpenWYD × 50% do texto de 2026-12-06) e offsets/ordem dos
  `MSG_Shop*` e `MSG_Dialog*` no cliente 7662.
- Lista tipo 3 para `merchant = 19` e recusa de compra/venda fora de `merchant = 1` no cliente 7662:
  `V` na referência OpenWYD; `H` no 7662 até captura.
- Formato do texto de diálogo aceito pelo cliente.

## 6. Evidência

- Decisão do dono em 2026-12-21 registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-13`)
  e em `planejamento-0.1.0/wyd-db/lacunas.md` §9, com as medições do PostgreSQL de dev e da
  referência OpenWYD.
- Decisão de 2026-12-06 preservada no que não foi supersado (diálogo, atomicidade, payloads).
- OpenWYD (`7404db3`): `Source/Code/TMSrv/_MSG_REQShopList.cpp:51-55` envia `ShopType=1` para
  `Merchant == 1` e `ShopType=3` para `Merchant == 19`; `SendFunc.cpp` (`SendShopList`, linhas
  1477-1520) preenche `MSG_ShopList` com `Carry[]` e `ShopType`; `_MSG_Buy.cpp:55-59` e
  `_MSG_Sell.cpp:105-109` rejeitam `Merchant != 1` (`V`).
- Prova futura: teste de compra/venda com saldo, de concorrência e de item fora do catálogo.
