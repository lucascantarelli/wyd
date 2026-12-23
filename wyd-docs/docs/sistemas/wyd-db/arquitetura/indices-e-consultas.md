> Pergunta: "quais leituras foram medidas, com que plano e tempo, e quais índices existem por prova e não por opinião?"
> Público: arquitetura, desenvolvimento e operação do `wyd-db`
> Dono: equipe do `wyd-db`

**Estado:** aceito.
reconferidos no inventário.

## 1. Regra

**Nenhum índice nasce sem consulta medida.** A prova é `EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)` em
banco recriado, com o predicado e a ordem da consulta real. Índice sem essa folha não entra na série.

## 2. Primeira medição (fase `B1`)

Seis consultas reais do código, medidas antes da série nova:

| # | Consulta no código | Tabela | Índice | Plano | Tempo |
|---|---|---|---|---|---:|
| Q1 | `character_load` | `game.character` | `pk_character` (existe) | Index Scan | 0,180 ms |
| Q2 | `session_load` | `game.session` | `pk_session` (existe) | Index Scan | 0,780 ms |
| Q3 | `item_do_slot` | `game.character_item` | `pk_character_item` (existe) | Index Scan | 1,057 ms |
| Q4 | `recusar_custodia_repetida` | `game.market_escrow` | **faltava** | Seq Scan, 3.000 linhas descartadas | 1,704 ms |
| Q5 | `persistir_ajuste` | `game.account_wallet` | `pk_account_wallet` (existe) | Index Scan sob `LockRows` | 0,239 ms |
| Q6 | criação de conta | `game.account` | `ix_account_person` (existe) | Index Scan + filtro | 0,242 ms |

Achado: `game.market_escrow` não tinha índice em `listing_ref`. A série ganhou o índice parcial
`ix_market_escrow_listing_retido` em `game.market_escrow (listing_ref) WHERE state = 'retido'`
(migration `0034`).

## 3. Cobertura completa das leituras

`crates/wyd-db/scripts/explain_cobertura.py` extrai as leituras literais e os `concat!` do crate e
mede cada uma no banco recriado:

| Medição | Valor |
|---|---:|
| leituras distintas medidas | 67 |
| falhas de `PREPARE`/`EXPLAIN` | 0 |
| leitura acima de 2 ms | 0 |
| `Seq Scan` restantes | catálogo `pg_namespace` e `schema_migrations` (39 linhas) |
| índice novo justificado | 2 (`ix_market_listing_vendedor_criado`, migration `0038`; `ix_channel_handoff_expira`, migration `0039`) |

A consulta `meus` do portal (listagem do vendedor) foi medida com 5.000 anúncios sintéticos:
antes, `Seq Scan` de 5.000 linhas com `Sort` em 4,354 ms; depois do índice
`(seller_account_id, created_at DESC)`, `Bitmap Index Scan` de 835 linhas em 2,799 ms.

## 4. Índices que existem por prova

| Índice | Tabela | Migration | Consulta que justificou |
|---|---|---|---|
| `ix_market_escrow_listing_retido` | `game.market_escrow` | `0034_custodia_listing_ref.sql` | `recusar_custodia_repetida` (Q4) |
| `ix_market_listing_vendedor_criado` | `game.market_listing` | `0038_market_listing_vendedor_criado.sql` | `meus` (listagem do vendedor) |
| `ix_channel_handoff_expira` | `game.channel_handoff` | `0039_channel_handoff.sql` | limpeza de tokens expirados há mais de 1 dia (`expires_at`) |

Os demais índices vêm das chaves primárias, únicas e das FKs já documentadas no dicionário de dados;
a série tem 40 arquivos e o `down` de cada índice novo o remove.

## 5. Como repetir a medição

```bash
# banco de dev recriado pelo compose
cargo test -p wyd-db --test sistema
crates/wyd-db/scripts/explain_cobertura.py
psql "$WYD_DB_DSN" -f crates/wyd-db/scripts/auditoria.sql
```

Nenhum índice entra sem uma linha nova nas tabelas §2–§4 e sem a migration correspondente com `down`.
O padrão de nome (`ix_`/`ux_`, coluna na ordem do filtro, parcial quando o filtro é fixo) está em
[`padroes-postgres.md`](padroes-postgres.md); a forma da série está em [`migracoes.md`](migracoes.md).
