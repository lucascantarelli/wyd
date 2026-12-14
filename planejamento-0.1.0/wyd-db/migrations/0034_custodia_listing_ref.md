> Pergunta: "por que o `0034_custodia_listing_ref.sql` cria um índice parcial e como eu reverto?"
> Público: desenvolvimento do banco e operação
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0034_custodia_listing_ref.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0034` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0034_custodia_listing_ref.sql` |
| Schema | `game` (sem tabela criada) |
| Posição | 34 de 38 (`V`) |
| Depende de | `0028` (`game.market_escrow`) |
| É dependência de | nada na série |
| Tabelas criadas | 0 |
| Índices criados | 1 |
| Triggers criados | 0 |

## 2. O que o `up` cria

```sql
CREATE INDEX ix_market_escrow_listing_retido
    ON game.market_escrow (listing_ref)
 WHERE state = 'retido';
```

A conferência de custódia repetida filtra `listing_ref` com `state = 'retido'`. Sem o índice, o plano faz `Seq Scan` em `game.market_escrow`; o comentário registra a medição de 3.001 linhas lidas para achar 1. O índice é parcial porque o filtro é fixo: só a custódia aberta é consultada.

## 3. O `down`

```sql
DROP INDEX game.ix_market_escrow_listing_retido;
```

O índice cai; os dados de custódia não são tocados.

## 4. Permissões

Nenhum `GRANT`/`REVOKE`. Quem lê a tabela já tem o privilégio de `0028`.

## 5. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT indexdef FROM pg_indexes WHERE indexname = 'ix_market_escrow_listing_retido';` → 1 linha, com `WHERE (state = 'retido'::text)`.
2. `EXPLAIN (ANALYZE, BUFFERS) SELECT id FROM game.market_escrow WHERE listing_ref = 42 AND state = 'retido';` → `Index Scan` no índice novo.
3. Aplicar o `down` e repetir 1 → 0 linhas.
4. Depois do `down`, repetir 2 → `Seq Scan` volta.

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| A tabela de custódia | `0028_portal_market.sql` |
| Índice de "meus anúncios" | `0038_market_listing_vendedor_criado.sql` |
| Limpeza de custódia antiga | operação; não há expurgo aqui |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
