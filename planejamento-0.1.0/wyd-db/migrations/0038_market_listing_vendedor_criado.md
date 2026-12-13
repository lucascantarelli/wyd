> Pergunta: "como a lista de anúncios do próprio vendedor deixa de varrer a tabela inteira do mercado?"
> Público: desenvolvimento e QA do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: [`proposta-auditoria-do-banco.md`](../docs/planos/proposta-auditoria-do-banco.md) §4.4; `ddl-confirmado.md` §5.34; `crates/wyd-db/src/adaptador/postgres/portal/mercado/leitura.rs`
> Revisado em: 2026-12-13

**Estado:** aceito (2026-12-13). É o `0038` da série; o índice nasceu de uma consulta do portal
medida com `EXPLAIN (ANALYZE, BUFFERS)`, conforme a regra de §4.4 da auditoria.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0038` |
| Arquivo | `crates/wyd-db/migrations/0038_market_listing_vendedor_criado.sql` |
| Schema | `portal` (sem tabela) |
| Posição | 38 de 38 |
| Depende de | `0028_portal_market.sql` (cria `portal.market_listing`) |
| É dependência de | nada |
| Tabelas criadas | 0 |
| Objetos criados | 1 índice |

## 2. A prova que originou o índice

A consulta `meus` do gateway (`portal/mercado/leitura.rs`) faz:

```sql
SELECT id, kind, item_index, price, status, escrow_ref, ends_at, created_at
  FROM portal.market_listing
 WHERE seller_account_id = $1
 ORDER BY created_at DESC;
```

Com 5.000 anúncios sintéticos distribuídos em seis contas, o `EXPLAIN` mediu `Seq Scan` de
5.000 linhas, 4.175 descartadas e `Sort` em 4,354 ms. Com o índice, o plano passou a
`Bitmap Index Scan` no índice novo, leu 835 linhas e caiu para 2,799 ms. A ordenação continua
explícita porque o planejador escolheu bitmap; o ganho está no filtro por vendedor.

## 3. DDL

```sql
-- migrate:up
CREATE INDEX ix_market_listing_vendedor_criado
    ON portal.market_listing (seller_account_id, created_at DESC);

-- migrate:down
DROP INDEX portal.ix_market_listing_vendedor_criado;
```

## 4. O que este arquivo não faz

- **Não cria tabela nem coluna.** O texto de `portal.market_listing` continua em `ddl-confirmado.md` §5.34.
- **Não expurga anúncio.** Retenção e fechamento são operação, não schema.
- **Não muda o contrato do portal.** A consulta e o envelope continuam iguais.

## 5. Provas

| Invariante | Como é verificado |
|---|---|
| a série continua contígua e termina em `0038` | `crates/wyd-db/tests/contrato/contrato_migrations.rs` |
| `up`/`down`/`up` verde | `crates/wyd-db/tests/runner/runner_pg.rs` |
| o índice existe depois do `up` e some no `down` | `make db-deploy-check` e `\d portal.market_listing` no compose |
