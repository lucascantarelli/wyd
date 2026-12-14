> Pergunta: "por que o `0038_market_listing_vendedor_criado.sql` cria um índice e como eu reverto?"
> Público: desenvolvimento do banco e do portal
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0038_market_listing_vendedor_criado.sql` (lido em 2026-12-14)
> Revisado em 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0038` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0038_market_listing_vendedor_criado.sql` |
| Schema | `portal` (sem tabela criada) |
| Posição | 38 de 38 — último da série (`V`) |
| Depende de | `0028` (`portal.market_listing`) |
| É dependência de | nada na série |
| Tabelas criadas | 0 |
| Índices criados | 1 |
| Triggers criados | 0 |

## 2. O que o `up` cria

```sql
CREATE INDEX ix_market_listing_vendedor_criado
    ON portal.market_listing (seller_account_id, created_at DESC);
```

A listagem "meus anúncios" do portal (`portal.market/leitura.rs`, consulta `meus`) filtra `seller_account_id` e ordena por `created_at DESC`. Sem o índice, o plano medido em 2026-12-13 leu 5.000 linhas e ordenou 835 para devolver uma conta. O índice cobre o filtro e a ordem na mesma árvore.

## 3. O `down`

```sql
DROP INDEX portal.ix_market_listing_vendedor_criado;
```

O índice cai; os anúncios não são tocados.

## 4. Permissões

Nenhum `GRANT`/`REVOKE`: quem lê a tabela já tem o privilégio de `0036`.

## 5. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT indexdef FROM pg_indexes WHERE indexname = 'ix_market_listing_vendedor_criado';` → 1 linha, com `(seller_account_id, created_at DESC)`.
2. `EXPLAIN (ANALYZE, BUFFERS) SELECT id FROM portal.market_listing WHERE seller_account_id = 7 ORDER BY created_at DESC LIMIT 20;` → `Index Scan`, sem `Sort`.
3. Aplicar o `down` e repetir 2 → `Seq Scan` e `Sort` voltam.

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| A tabela de anúncio | `0028_portal_market.sql` |
| Índice da conferência de custódia | `0034_custodia_listing_ref.sql` |
| Paginação da lista | `wyd-portal`/`wyd-admin` |
| Limpeza de anúncio expirado | operação; não há expurgo aqui |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
