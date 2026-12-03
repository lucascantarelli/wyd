# 0023 — seed de regras de refino, gemas, SANC, composição e acessório

> Pergunta: "o que o `0023_seed_rules.sql` escreve, e por que 15 regras de acessório ficam de fora?"
> Público: curadoria de conteúdo, quem revisa o seed e quem consome as tabelas de regra
> Dono: equipe do `wyd-db`
> Base: `plano-migrations.md` §4; `0023_seed_rules.sql`; `0021_content_rules.md`;
> `migrations-checklist.md` §2 e §5
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03)

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0023` |
| Arquivo | `crates/wyd-db/migrations/0023_seed_rules.sql` |
| Schema | `content` |
| Posição | 23 de 35 |
| Depende de | `0021_content_rules.sql` (cinco tabelas de regra), `0013`/`0014` (`item_effect`, `item_catalog`) |
| É dependência de | o motor de refino/composição e o catálogo de acessórios |
| Objetivo | carregar refino, gemas, SANC, composição e 52 regras de acessório |

O `up` é o arquivo versionado; o `down` apaga as linhas na ordem inversa e remove os quatro códigos
de gema que este seed acrescenta ao vocabulário.

## 2. O que o seed escreve (`V`, 2026-12-03)

| Tabela | Linhas | Conteúdo |
|---|---:|---|
| `content.refine_rate` | 15 | 5 passos `compose` + 10 passos `dust` |
| `content.item_effect` | 4 | `drop`, `pierce`, `exp`, `absorb` (novos slugs) |
| `content.refine_gem_effect` | 4 | itens 3386–3389, refino 10–15 |
| `content.sanc_rate` | 36 | 3 pós (`AMAGO`, `PL`, `PO`) × 12 índices |
| `content.combine_value` | 36 | famílias `Aylin`, `Compositor`, `Odin`, `Powder` |
| `content.accessory_refine_rule` | 52 | 26 `belt` + 26 `necklace` |
| **Total** | **147** | 15 + 4 + 4 + 36 + 36 + 52 |

Os 4 efeitos de gema elevam `content.item_effect` de 55 (seed `0017`) para **59** na série completa.
As 36 células SANC são `3 × 12`; as 36 composições são os pares família/chave do arquivo, não uma
matriz sintética.

## 3. Acessórios: 52 de 67

O arquivo legado `0038_seed_acessorio_refino.sql` declara **67** regras; 15 ficam fora porque o bônus
de falha de 10% exigiria `fail_bonus_item = 'Lágrima de Bahamut'`, item que não existe no catálogo
7662. O `0021` tem `CHECK (fail_bonus_item IS NOT NULL OR fail_bonus_bps = 0)`; gravar 10% sem o item
seria inventar dado. As 52 entram com `fail_bonus_item = NULL` e `fail_bonus_bps = 0`.

Evidência do legado: `0038` linhas 24–52; o `item-list.json`/`Itemname.csv` do 7662 só têm 4.118
`Lágrima_Angelical`; `grep -rIn -i 'bahamut tear' deprecated` encontra apenas comentários. A ausência
está declarada no cabeçalho do seed e não é preenchida por aproximação.

## 4. Ordem, dependências e rollback

O `up` insere refino → efeitos de gema → gemas → SANC → composição → acessórios. O `down` é o inverso
e remove somente o que este arquivo escreveu:

```sql
DELETE FROM content.accessory_refine_rule;
DELETE FROM content.combine_value;
DELETE FROM content.sanc_rate;
DELETE FROM content.refine_gem_effect;
DELETE FROM content.refine_rate;
DELETE FROM content.item_effect WHERE slug IN ('drop', 'pierce', 'exp', 'absorb');
```

O `down` roda antes do `down` de `0017`; os 55 efeitos-base continuam até `0017` ser revertido. O ciclo
`up → down → up` foi provado no runner em 2026-12-03 (35 migrations, ledger 0 após o `down`).

## 5. Contratos e invariantes

- `refine_rate` tem PK/`CHECK` de faixa e `rate_bps` entre 0 e 10.000; os 15 valores são cópia do
  arquivo, não média calculada.
- `refine_gem_effect.item_index` referencia `content.item_catalog` (`23503` se o item não existir);
  os quatro itens 3386–3389 existem no `0017`.
- `refine_gem_effect.effect_code` referencia `content.item_effect`; por isso os quatro slugs são
  inseridos antes das gemas.
- `sanc_rate` e `combine_value` usam `rate_bps`; a conversão de percentual é `×100`, não um valor
  inventado.
- `accessory_refine_rule` exige receita, passos e `fail_bonus_item`/`fail_bonus_bps` coerentes com o
  `CHECK` de `0021`.
- O seed não tem `ON CONFLICT`; o runner aplica uma vez por ledger. O `item_effect` usa
  `ON CONFLICT (slug) DO NOTHING` para os quatro códigos.

## 6. Permissões

Sem `GRANT`/`REVOKE` próprio; vale o default privilege de `0001`. `wyd_game`, `wyd_portal` e
`wyd_read` leem; ninguém escreve em runtime. `wyd_migrator` aplica o `up`/`down`.

## 7. Prova de execução

```sql
SELECT 'refine' AS tabela, count(*) FROM content.refine_rate
UNION ALL SELECT 'gem', count(*) FROM content.refine_gem_effect
UNION ALL SELECT 'sanc', count(*) FROM content.sanc_rate
UNION ALL SELECT 'combine', count(*) FROM content.combine_value
UNION ALL SELECT 'accessory', count(*) FROM content.accessory_refine_rule
UNION ALL SELECT 'effects', count(*) FROM content.item_effect;
-- 15 / 4 / 36 / 36 / 52 / 59
```

O `db-test` limpo de 2026-12-03 devolveu 15, 4, 36, 36, 52 e 59; após o `down`, as cinco tabelas de
regra ficam vazias, os quatro efeitos de gema somem e os 55 efeitos do `0017` permanecem.

## 8. O que este arquivo não decide

- As 15 regras com Bahamut Tear continuam fora; falta o item, não uma decisão de conveniência.
- A semântica de jogo de cada taxa; pertence ao domínio de refino/composição.
- Nenhum valor de `fail_bonus_bps` é preenchido sem `fail_bonus_item`; o `CHECK` impede.
