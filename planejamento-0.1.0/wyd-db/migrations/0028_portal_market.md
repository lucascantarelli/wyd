> Pergunta: "o que o arquivo `0028_portal_market.sql` cria para o mercado, quem pode escrever e como eu reverto?"
> Público: desenvolvimento do portal, arquitetura e segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0028_portal_market.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0028` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0028_portal_market.sql` |
| Schema | `portal` (10 tabelas) e `game` (1 tabela) |
| Posição | 28 de 38 (`V`) |
| Depende de | `0001` (`ops.fn_set_updated_at`) e `0009`/`0006` (`game.character_item`, `game.character`) |
| É dependência de | `0034` e `0038` (índices em `game.market_escrow` e `portal.market_listing`) e `0036` (`GRANT` do gateway) |
| Tabelas criadas | 11 |
| Índices criados | 16 |
| Triggers criados | 4 |

O cabeçalho do `.sql` ainda diz `0028_portal_market` (`V`, linha 1). Vale o nome do arquivo, `0028_portal_market.sql`.

## 2. O que o `up` cria

| Tabela | Guarda |
|---|---|
| `portal.market_wallet` | saldo de crédito do portal por conta, moeda `portal_credit` |
| `portal.market_ledger` | extrato do crédito: tipo, valor, saldo após e chave de idempotência |
| `portal.market_fee_rule` | taxa em bps por data de vigência |
| `portal.market_listing` | anúncio: item, estado do item, tipo, preço, compra direta, taxa, prazo e estado |
| `portal.market_bid` | lance por anúncio e comprador, com estado e retenção no extrato |
| `portal.market_transaction` | transação liquidada: preço bruto, taxa, líquido e chave de idempotência |
| `portal.market_review` | avaliação da transação, nota 1–5 e estado de visibilidade |
| `portal.market_reputation` | contadores e soma de notas por conta |
| `portal.market_notification` | aviso do mercado por conta, tipo e referência |
| `portal.market_dispute` | disputa da transação: motivo, estado e desfecho |
| `game.market_escrow` | custódia do item retirado do personagem, com referência ao anúncio e à transação |

Índices principais: `ix_market_listing_item_status_preco`, `ix_market_listing_status_prazo` (parcial), `ux_market_bid_comprador_ativo` (parcial), `ux_market_dispute_aberta` (parcial), `ix_market_escrow_estado` e as chaves únicas de idempotência do extrato, da transação e da custódia.

Triggers de `updated_at`: `market_wallet`, `market_listing`, `market_reputation` e `market_dispute`.

## 3. Contratos que o arquivo fixa

- Anúncio ativo **exige** custódia (`escrow_ref` não nulo); o item sai da mochila antes da venda.
- Leilão exige prazo (`ends_at`); venda direta não tem prazo. `buyout_price >= price`.
- `market_ledger.amount <> 0`, `balance_after >= 0` e chave de idempotência única.
- `market_transaction` exige `fee_amount + net_amount = price_gross`, comprador diferente de vendedor e uma transação por anúncio.
- `market_reputation` exige `(rating_count = 0) = (rating_sum = 0)`; nenhum contador negativo.
- Uma avaliação por transação; nota entre 1 e 5.
- Uma disputa aberta por transação. Desfecho de comprador ou vendedor exige `resolution` e `decided_by_person_id`.
- `game.market_escrow` exige `(state = 'retido') = (closed_at IS NULL)`.

## 4. Privilégios do próprio arquivo

```sql
REVOKE UPDATE, DELETE ON portal.market_ledger FROM wyd_portal;
REVOKE INSERT, UPDATE, DELETE ON game.market_escrow FROM wyd_game;
GRANT SELECT, INSERT, UPDATE ON game.market_escrow TO wyd_admin;
```

O extrato do crédito é append-only para o portal; o jogo não escreve na custódia, e o admin a fecha. O `down` não espelha os `REVOKE`: o privilégio morre com a tabela.

## 5. O `down`

O `down` derruba as 11 tabelas em ordem inversa, começando por `game.market_escrow`. O dado do mercado e a custódia se perdem.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema IN ('portal', 'game');` antes e depois: a diferença é 11.
2. `INSERT` em `market_listing` com `status = 'ativo'` e `escrow_ref` nulo → `23514`.
3. `INSERT` em `market_listing` com `kind = 'leilao'` e `ends_at` nulo → `23514`.
4. `INSERT` em `market_transaction` com `fee_amount + net_amount <> price_gross` → `23514`.
5. `SET ROLE wyd_portal; UPDATE portal.market_ledger SET amount = 0;` → `42501`.
6. `SET ROLE wyd_game; INSERT INTO game.market_escrow...` → `42501`.
7. Repetir uma chave de idempotência no extrato → `23505`.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Fluxo de compra, lance e fechamento | `wyd-admin`/`wyd-portal` e `proposta-auditoria-do-banco.md` |
| Cobrança real do crédito | provedor externo; o banco guarda o saldo |
| Expurgo de notificação e de extrato | `proposta-retencao-pendente.md` |
| Índices de leitura medidos depois | `0034` e `0038` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
