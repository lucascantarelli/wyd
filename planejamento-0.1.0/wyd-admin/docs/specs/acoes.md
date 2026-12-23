> Pergunta: "o que exatamente cada ação do admin grava em `game` e sob quais constraints?"
> Público: Desenvolvedor do `wyd-admin` e revisor de schema
> Dono: `wyd-admin` + `wyd-db`
> Base: `ddl-confirmado.md` §5.2, §5.5, §5.14; `plano-migrations.md` §3; `padrao-banco.md` §11; `wyd-db/armaria-e-mercado.md` §3.11 e §5 (custódia de item)
> Revisado em: 2026-12-22

**Estado:** proposto (2026-11-21); custódia de item acrescentada em 2026-11-22 (§8); imposto e preço
implementados em 2026-12-01 (§6 e §7); kick e broadcast implementados em 2026-12-01 (§4 e §5); log
estruturado e nota do kick sem PII em 2026-12-01 (ADM-09). As oito seções têm SQL ou chamada de
controle e teste em `crates/wyd-admin/`; a forma nova de §7 (preço global, `INSERT`) foi decidida
em 2026-12-22 e sua execução depende da `0040` e do ajuste de código (`planejamento-0.1.0/wyd-db/lacunas.md` §9.1.3).

## Regra comum

Toda ação roda em **uma transação** com isolamento `READ COMMITTED`:

1. valida cabeçalhos, papel (ou titular, nas rotas de §8) e corpo — nada toca o banco antes disso;
2. abre transação, registra a chave de idempotência como `in_progress` em `ops.idempotency_record`;
3. executa a escrita com conferência otimista (`expected_*`) quando a rota exige;
4. grava `ops.audit_log` com o mesmo `trace_id`;
5. marca a chave como `completed` com o corpo de resposta;
6. `COMMIT`. Falha em qualquer passo = `ROLLBACK` e chave `failed` (permite repetir).

**O `COMMIT` nunca publica `in_progress`:** a linha nasce aberta e é fechada dentro da mesma transação, e
só o estado fechado é visível a outra sessão. É por isso que a segunda chamada com a mesma chave espera o
`COMMIT` alheio e, estourando o `lock_timeout` de 1,5 s (dentro do prazo de 2 s da transação), recebe `409 ADM_IDEMPOTENCY_IN_PROGRESS` — não existe chave presa
nem lease a expirar. Tabela, colunas e retenção (7 dias) estão em `ddl-confirmado.md` §5.33 (`0033`,
`LAC-ADM-02` e `LAC-ADM-06` fechadas em 2026-11-22).

O log estruturado (ADM-09) é uma linha JSON por ação, emitida depois da resposta: `trace_id`, ação
fechada, rota-modelo, resultado, status e `audit_id`. Corpo, nota, mensagem, token e cabeçalho não
entram no evento; a trilha de negócio continua em `ops.audit_log`, na mesma transação da escrita.

## 1. Moderação de conta

- **Tabela:** `game.account_moderation` (PK `account_id`, FK `RESTRICT` para `account` e para
  `person` em `blocked_by`).
- **Sequência:** `SELECT … FOR UPDATE` da linha; bloqueia se `expected_blocked` divergir; `INSERT … ON
  CONFLICT (account_id) DO UPDATE` com `blocked`, `reason`, `blocked_by = staff`, `blocked_at = now()`
  quando bloqueia, `blocked_at = NULL` quando desbloqueia.
- **Constraints que podem recusar:** `ck_account_moderation_motivo`, `ck_account_moderation_instante`,
  `ck_account_moderation_autor`.
- **Desbloqueio:** `reason` e `blocked_by` **permanecem** (o DDL só exige `blocked_at` nulo); a
  resposta informa o motivo histórico. O `H` de `wyd-db/docs/dicionario-dados/dominio-moderacao.md`
  não muda por causa desta rota.
- **Auditoria:** `action = 'admin.account.moderate'`, `target = 'account:<id>'`, detalhe com
  `before/after` de `blocked`.

## 2. Ajuste de carteira

- **Tabelas:** `game.account_wallet` (PK `account_id`) e `game.account_ledger`.
- **Sequência:** `SELECT coin FROM account_wallet WHERE account_id = $1 FOR UPDATE`; 404 se não
  existir; 409 se `coin <> expected_coin`; calcula `novo = coin + delta`; 422 se `novo < 0` ou
  `> 2147483647`; `UPDATE account_wallet`; `INSERT account_ledger (delta, balance_after, reason)`.
- **Constraints:** `ck_account_wallet_coin`, `ck_account_ledger_delta` (`delta <> 0`),
  `ck_account_ledger_balance`, `ck_account_ledger_reason` (1–64).
- **Regra:** não existe `UPDATE` de carteira sem linha no ledger (`M16`).
- **Auditoria:** `action = 'admin.wallet.adjust'`, `target = 'account:<id>'`, detalhe com `delta`,
  `before`, `after`, `ledger_id`; **nunca** o motivo com PII.

## 3. Configuração de canal

- **Tabela:** `game.server_channel` (PK `(group_id, channel)`).
- **Sequência:** 422 se `channel = 0` (linha de status); `UPDATE … WHERE group_id = $1 AND channel =
  $2`; 404 se nenhuma linha; confere `max_players >= 0` e `role IN ('normal','verde')`.
- **Constraints:** `ck_server_channel_jogavel`, `ck_server_channel_max`, `ck_server_channel_role`.
- **Sem `INSERT`:** canal novo é dado de instalação, não ação de portal.
- **Auditoria:** `action = 'admin.channel.update'`, `target = 'channel:<group>:<channel>'`.

## 4. Kick de sessão

- **Tabelas:** `game.session` (PK `id`; FK `RESTRICT`).
- **Sequência:** valida a nota opcional (até 200 caracteres) e abre a transação; reserva a chave;
  `SELECT … FOR UPDATE` da sessão; 404 se não existir; 409 se `released_at` não nulo; envia
  `{"action":"kick","session_id":<id>}` ao processo do canal por `POST /internal/v1/control`;
  **após o ack `200 {delivered_to} `**, `UPDATE game.session SET released_at = now(),
  released_reason = 'admin'`; audita e fecha a chave no mesmo `COMMIT`.
- **Transação durante o ack:** a chave e a linha da sessão ficam reservadas enquanto o cliente espera
  o ack de até 1,5 s por destino; o prazo total de kick e broadcast é 3,5 s (2 s de transação +
  1,5 s de ack). É isso que impede duas chamadas concorrentes de enviarem o kick duas vezes; a
  escrita local só é publicada depois do ack.
- **Constraint:** `ck_session_motivo` exige o par `released_at`/`released_reason` coerente.
- **Falha do servidor:** `ROLLBACK` sem `released_at`, auditoria ou chave; `503` para indisponibilidade
  e `504` para timeout (estado incerto no processo do canal; a sessão local fica intacta).
- **Nota:** é validada (até 200 caracteres), mas **não** vai para o banco nem para o log: texto livre é
  canal de PII. O evento estruturado registra apenas a ação, a rota, o resultado e o `audit_id`.
- **Auditoria:** `action = 'admin.session.kick'`, `target = 'session:<id>'`, detalhe com
  `group_id`, `channel`, `released_at` e `trace_id`.

## 5. Broadcast

- **Tabela:** nenhuma.
- **Sequência:** valida `message` (1–200 caracteres) e escopo exclusivo (`{group_id, channel}` ou
  `{all: true}`); reserva a chave; envia `{"action":"broadcast","message":…,"scope":…}` ao
  processo do canal. Em `all`, fala com todos os processos configurados em paralelo e soma os
  `delivered_to`; qualquer processo sem ack desfaz a transação inteira (`503`/`504`, sem auditoria).
- **Sem escrita de jogo:** não há `INSERT` em tabela de jogo e a mensagem não é persistida; o detalhe
  da auditoria guarda escopo, `delivered_to`, tamanho da mensagem e `trace_id`.
- **Auditoria:** `action = 'admin.broadcast'`, `target = 'channel:<group>:<channel>'` ou `'all'`.
- **Configuração do elo:** `WYD_SERVER_CONTROL_URLS=grupo:canal=URL,…` e
  `WYD_SERVER_CONTROL_TOKEN`; a URL é o endpoint completo de controle do processo daquele canal.

## 6. Imposto de cidade

- **Tabela:** `game.city`, PK `code TEXT` e coluna `tax_rate_bps` (DDL em `0011`).
- **Sequência:** 422 fora de 0–10.000 (`ck_city_imposto`) antes da transação; `SELECT tax_rate_bps …
  FOR UPDATE`; 404 se o `code` não existir; 409 se divergir do `expected_tax_rate_bps`;
  `UPDATE game.city SET tax_rate_bps = $2 WHERE code = $1`; auditoria e chave de idempotência no
  mesmo `COMMIT`. Não há `INSERT`: cidade é dado de instalação.
- **Auditoria:** `action = 'admin.city.tax'`, `target = 'city:<code>'`, detalhe com `before/after` de
  `tax_rate_bps` e o `trace_id` da requisição.

## 7. Preço de item

- **Rota:** `PUT /items/{item_index}/price` (decidida em 2026-12-22); a rota antiga
  `/items/{item_index}/prices/{npc_id}` sai do catálogo e responde `404`.
- **Tabela:** `game.item_price`, preço global por `item_index` (PK `item_index` na `0040`; até a
  execução, a PK vigente em `0011` é composta `(item_index, npc_id)`) e colunas
  `buy_price`/`sell_price`.
- **Sequência:** 422 se qualquer preço novo for negativo, antes da transação; confere o item em
  `content.item_catalog` (`SELECT` de `wyd_admin` desde `0033`) e devolve 404 sem escrever se o item
  não existir; `SELECT buy_price, sell_price … FOR UPDATE` por `item_index`; linha ausente: a
  conferência otimista trata a ausência como `0/0` — `expected_*` divergente é 409 sem escrever e
  `0/0` faz `INSERT` de `(item_index, buy_price, sell_price)` (`created_at`/`updated_at` pelos
  defaults `now()`, porque o trigger é `BEFORE UPDATE`); linha existente: 409 se `expected_*`
  divergir, senão `UPDATE`; auditoria e chave de idempotência no mesmo `COMMIT`. A `0040` concede
  `INSERT` a `wyd_admin` para a rota criar a primeira linha de override (`planejamento-0.1.0/wyd-db/lacunas.md` §9.1.2); `DELETE`
  continua negado. `200` devolve `{item_index, buy_price, sell_price, updated_at, audit_id}` (sem
  `npc_id`).
- **Auditoria:** `action = 'admin.item.price'`, `target = 'item:<item_index>'`, detalhe com
  `before/after` dos dois preços (`before` é `null` no `INSERT`, os preços antigos no `UPDATE`) e o
  `trace_id` da requisição.

## 8. Custódia de item do mercado

Rotas 8–11 de §4.9–§4.12 do [contrato C4](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md). O ator é a conta do jogador
(`X-Actor-Account-Id`), não staff, e nenhuma delas chama o `wyd-server`. A tabela `game.market_escrow` tem
DDL aprovado em 2026-11-22: lote `0028_portal_market.sql`, texto em `ddl-confirmado.md` §5.34 e forma em
`wyd-db/armaria-e-mercado.md` §3.11 (`LAC-ADM-07` fechada em `M31`).

### 8.1 Custodiar (`POST /characters/{character_id}/escrow`)

- **Tabelas:** `game.character_item` (PK `(character_id, slot)`) e `game.market_escrow`.
- **Sequência:** `422` se `slot` fora de 0–79; `SELECT … FROM character_item WHERE character_id = $1
  AND slot = $2 FOR UPDATE`; `404` se não existir; `409 ADM_STATE_MISMATCH` se `item_index <>
  expected_item_index`; lê `game.character.account_id` e recusa `403` se não for a conta do ator;
  `409 ADM_ITEM_ALREADY_HELD` se já houver escrow `retido` com o mesmo `listing_ref`; `DELETE` da linha;
  `INSERT market_escrow` com o retrato e `state = 'retido'`.
- **Constraints que podem recusar:** `uq_market_escrow_idempotency`, `ck_market_escrow_estado`.
- **Pilha:** `qty` vai inteiro para a custódia; dividir pilha fica fora da `0.1.0`.
- **Auditoria:** `admin.escrow.hold`, `target = 'character:<id>:slot:<slot>'`, detalhe com
  `item_index`, `qty`, `listing_ref` e `escrow_id`.

### 8.2 Entregar (`POST /escrows/{escrow_id}/deliver`)

- **Tabelas:** `game.market_escrow`, `game.character`, `game.character_item` (destino).
- **Sequência:** `SELECT … FROM market_escrow WHERE id = $1 FOR UPDATE`; `404`; `409 ADM_ESCROW_STATE`
  se `state <> 'retido'`; confere que o personagem de destino pertence à conta do ator (`403` se não);
  calcula o menor slot livre em 16–79; sem slot livre devolve `409 ADM_INVENTORY_FULL` **sem escrita**;
  `INSERT character_item` com o retrato; `UPDATE market_escrow SET state = 'entregue'`.
- **Constraints:** `pk_character_item` impede colisão de slot; `ck_character_item_qtd`, `_refino` e
  `_gema*` aceitam o retrato porque ele veio de uma linha válida na origem.
- **Auditoria:** `admin.escrow.deliver`, `target = 'escrow:<id>'`, detalhe com `character_id` e `slot`.

### 8.3 Devolver (`POST /escrows/{escrow_id}/return`)

- **Sequência:** igual a 8.2, com o personagem de **origem**; `409 ADM_INVENTORY_FULL` mantém a custódia
  em `retido` (o item nunca é descartado); `UPDATE market_escrow SET state = 'devolvido'`.
- **Auditoria:** `admin.escrow.return`, `target = 'escrow:<id>'`, detalhe com `reason`
  (`expirado`/`disputa_vendedor`) e `slot`.

### 8.4 Cancelar (`POST /escrows/{escrow_id}/cancel`)

- **Sequência:** igual a 8.3 em efeito (`retido → devolvido`); a pré-condição “sem lance ativo” é do
  **portal**, porque `market_bid` é tabela dele; o admin não consulta `portal` (`RN-ADM-007`).
- **Auditoria:** `admin.escrow.cancel`, mesmo `target`, sem `reason` de domínio.

### Invariantes das quatro

1. O item existe em um lugar só: `character_item`, escrow `retido` ou já entregue. As duas escritas de
   cada operação acontecem na mesma transação.
2. `market_escrow` não é apagada: `retido → entregue` ou `retido → devolvido`, estado terminal não volta.
3. Mochila cheia não perde item: `409` sem escrita, repetível com a mesma chave depois de liberar espaço.
4. Nenhuma delas compensa erro com fila ou escrita posterior; `ops.delivery_queue` **não** é usada para
   custódia.

## O que nenhuma ação faz

- Não escreve em `portal`: moderação de pessoa, sessão de portal, CMS e `portal.kingdom_cape_price`
  são do BFF.
- Não apaga linha: bloqueio, kick e preço são estado, não `DELETE`. **Exceção única:** `custodiar`
  (§8.1) remove a linha de `game.character_item` porque a instância passa a `game.market_escrow` na
  mesma transação — é movimentação de item, não descarte de dado.
- Não grava `ops.audit_log` em transação separada: se a ação não commita, a trilha não existe.
- Não compensa erro com escrita local, fila ou “tentar de novo depois”.
