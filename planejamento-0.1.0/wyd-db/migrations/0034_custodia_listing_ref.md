> Pergunta: "como a conferência de custódia repetida do `wyd-admin` deixa de varrer `game.market_escrow` inteira?"
> Público: desenvolvimento e QA do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: [`proposta-auditoria-do-banco.md`](../docs/planos/proposta-auditoria-do-banco.md) §4.2 (Q4) e §4.4; `ddl-confirmado.md` §5.34; `crates/wyd-db/src/porta/mercado/custodia.rs`
> Revisado em: 2026-12-13

**Estado:** aceito (2026-12-13). É o `0034` da série renumerada por `B3` (2026-12-12); o `0034` que esta
pasta ainda numera como `0034_portal_market.md` pertence à numeração anterior e continua sendo o dono das
onze tabelas do mercado. Aqui só entra um índice, sem tabela e sem coluna.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0034` (primeiro livre depois do `0033_gateway_read_grants`) |
| Arquivo | `crates/wyd-db/migrations/0034_custodia_listing_ref.sql` |
| Schema | `game` (sem tabela) |
| Posição | 34 de 34 |
| Depende de | `0028_portal_market.sql` (cria `game.market_escrow`) |
| É dependência de | nada: nenhuma view e nenhum arquivo posterior |
| Tabelas criadas | 0 |
| Objetos criados | 1 índice parcial |

## 2. A prova que originou o índice

`proposta-auditoria-do-banco.md` §4.2 (Q4) mediu a consulta do código que recusa custódia repetida
(`crates/wyd-db/src/porta/mercado/custodia.rs`): `SELECT 1 FROM game.market_escrow WHERE listing_ref = $1
AND state = 'retido' LIMIT 1`. Sem índice em `listing_ref`, o plano foi `Seq Scan` com 3.001 linhas lidas e
3.000 descartadas, em 1,704 ms. `ix_market_escrow_estado (state, created_at)` não ajuda: com todas as linhas
no mesmo estado, não reduz nada.

Regra do `wyd-db` que continua valendo: índice nasce de consulta medida. Esta é a única das seis consultas
de Q1–Q6 que não usava índice existente.

## 3. DDL

```sql
-- migrate:up
CREATE INDEX ix_market_escrow_listing_retido
    ON game.market_escrow (listing_ref)
 WHERE state = 'retido';

-- migrate:down
DROP INDEX game.ix_market_escrow_listing_retido;
```

O índice é **parcial** porque o filtro é fixo: só a custódia aberta (`retido`) é consultada; `entregue` e
`devolvido` são histórico, e indexá-las só custaria escrita.

## 4. O que este arquivo não faz

- **Não cria tabela nem coluna.** O texto de `game.market_escrow` continua em `ddl-confirmado.md` §5.34.
- **Não altera `SCHEMA_VERSION`.** O topo da série é o maior número de arquivo, e o runner lê a pasta.
- **Não expurga histórico.** Retenção de custódia fechada é política de operação, fora do schema.

## 5. Provas

| Invariante | Como é verificado |
|---|---|
| a série continua contígua e termina em `0034` | `crates/wyd-db/tests/contrato/contrato_migrations.rs`, teste `serie_viva_respeita_a_forma_e_a_contiguidade` |
| `up`/`down`/`up` verde | alvos `reversibilidade` e `runner` de `crates/wyd-db/tests/` |
| o índice existe depois do `up` e some no `down` | `\d game.market_escrow` no banco de dev do compose |
