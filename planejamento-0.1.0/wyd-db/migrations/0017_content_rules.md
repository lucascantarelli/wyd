> Pergunta: "o que o arquivo `0017_content_rules.sql` cria, o que ele não decide e como eu reverto?"
> Público: desenvolvimento e arquitetura de schema
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0017_content_rules.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0017` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0017_content_rules.sql` |
| Schema | `content` (5 tabelas) |
| Posição | 17 de 38 (`V`) |
| Depende de | `0001` (schema e default privileges), `0013` (`content.item_effect`), `0014` (`content.item_catalog`) |
| É dependência de | `0018` (as três tabelas de override apontam para cá) |
| Tabelas criadas | 5 |
| Índices criados | 1 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0017_content_rules` (`V`, linha 1). Vale o nome do arquivo, `0017_content_rules.sql`.

## 2. O que o `up` cria

Regras base de refino, SANC, composição, gema e acessório:

| Tabela | Guarda |
|---|---|
| `refine_rate` | taxa em bps por `kind` (`dust`, `compose`) e passo 1–15 |
| `refine_gem_effect` | efeito de gema por `item_index`, com valor fixo, valor por nível e faixa de refino |
| `sanc_rate` | taxa em bps por pó (`PO`, `PL`, `AMAGO`) e índice de refino 0–15 |
| `combine_value` | valor de composição por família e chave: ou `rate_bps`, ou `coin` (BIGINT) |
| `accessory_refine_rule` | regra de refino de acessório por tipo, receita e passo, com modo de falha |

Índice: `ix_accessory_refine_rule_fail_bonus_item`, parcial em `fail_bonus_item IS NOT NULL` (o filho nulável da FK não fica fora do prefixo da PK).

Nenhum `COMMENT ON`: a semântica fica nesta página, como o cabeçalho do arquivo declara.

## 3. Contratos que o arquivo fixa

- Toda taxa em bps fica entre 0 e 10000.
- `combine_value` aceita **um** tipo de valor: `rate_bps` **ou** `coin`, nunca os dois e nunca nenhum (`ck_combine_value_one_unit`).
- `refine_gem_effect` exige `max_refine >= min_refine` e faixa dentro de 0–15.
- `accessory_refine_rule` exige `step_to = step_from + 1`, `step_from` entre 0 e 14 e `fail_mode` em `keep`, `reset` ou `destroy`.
- `fail_bonus_item` pode ser nulo; `fail_bonus_bps` acima de 0 exige item de bônus preenchido.
- `sanc_rate.powder` só aceita `PO`, `PL` ou `AMAGO`; `refine_rate.kind` só aceita `dust` ou `compose`.

## 4. O `down`

O `down` derruba as 5 tabelas em ordem inversa, sem `CASCADE`, e avisa que o dado se perde.

## 5. Permissões

Nenhum `GRANT`/`REVOKE` novo: o default privilege de `0001` já dá `SELECT` em `content`. Base seed-only, leitura em runtime.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'content';` antes e depois: a diferença é 5.
2. `INSERT` em `combine_value` com `rate_bps` e `coin` preenchidos → `23514` em `ck_combine_value_one_unit`.
3. `INSERT` em `combine_value` com os dois nulos → `23514`.
4. `INSERT` em `refine_gem_effect` com `max_refine = 9` e `min_refine = 10` → `23514`.
5. `INSERT` em `accessory_refine_rule` com `step_to = step_from + 2` → `23514`.
6. Aplicar o `down`: as 5 tabelas somem e `SELECT to_regclass('content.refine_rate');` → `NULL`.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Os valores de taxa, receita e material | seed do `wyd-db`; o arquivo não tem `INSERT` |
| Edição do staff sobre estas três famílias | `0018_content_overrides.sql` |
| Significado histórico de `kind` de acessório | `H`; o arquivo fixa o alfabeto, não a origem no cliente |
| Uso das taxas no tick (arredondamento, ordem) | runtime do servidor |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
