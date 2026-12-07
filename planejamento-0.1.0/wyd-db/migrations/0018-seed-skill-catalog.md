# 0018 — seed do catálogo de skills

> Pergunta: "o que o `0018_seed_skill_catalog.sql` escreve, quantas skills têm classe/linhagem e como
> o seed volta atrás?"
> Público: curadoria de conteúdo, quem revisa o seed e quem consome `content.skill_catalog`
> Dono: equipe do `wyd-db`
> Base: `plano-migrations.md` §4; `0018_seed_skill_catalog.sql`; `0015_content_skill.md`;
> `0016-seed-taxonomy.md`; `migrations-checklist.md` §2 e §5
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03)

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0018` |
| Arquivo | `crates/wyd-db/migrations/0018_seed_skill_catalog.sql` |
| Schema | `content` |
| Posição | 18 de 35 |
| Depende de | `0015_content_skill.sql` (tabela `skill_catalog`), `0016` (`game_class` e `skill_lineage`) |
| É dependência de | conteúdo de progressão/combate; nenhum seed posterior altera estas linhas |
| Objetivo | carregar 154 skills: 151 do cliente 7662 + 3 publicadas pela Kersef |

O `up` é o arquivo versionado; o `down` apaga `content.skill_catalog`.

## 2. O que o seed escreve (`V`, 2026-12-03)

| Medida | Linhas |
|---|---:|
| `content.skill_catalog` | **154** |
| Skills do cliente 7662 | 151 |
| Skills da Kersef | 3 (`103`, `104`, `105`) |
| Com `lineage_slug` preenchido | **72** (69 do cliente + 3 Kersef) |
| Com `class_slug` preenchido | **72** |
| Sem linhagem (`NULL`) | 82 |
| Linhagens disponíveis em `0016` | 13 |
| Classes disponíveis em `0016` | 6 |

As 3 linhas da Kersef são `103: Roubar_Dinheiro` (`huntress`/`trade`), `104:
Evocar_Lobo_Selvagem` (`beastmaster`/`evocation`) e `105: Metamorfose_Superior`
(`beastmaster`/`nature`). As 154 linhas têm `class_slug`/`lineage_slug` válidos ou `NULL`; nenhuma
referência aponta para slug inexistente.

O valor **63** que aparece em páginas antigas do planejamento é a contagem anterior à conferência do
seed; a consulta no banco limpo devolve **72** vínculos de linhagem (69 do cliente + 3 Kersef). Esta
página registra o valor medido do arquivo aplicado, não o número antigo.

## 3. Ordem, dependências e rollback

O `up` insere as 154 linhas em um único `INSERT`; as FKs de classe/linhagem vêm de `0016`, que roda
antes. O `down` é exato:

```sql
DELETE FROM content.skill_catalog;
```

O `down` roda antes do `down` de `0016`; não apaga `game_class` nem `skill_lineage`. O ciclo
`up → down → up` foi provado no runner em 2026-12-03 (35 migrations, ledger 0 após o `down`).

## 4. Contratos e invariantes

- `skill_index` é PK; o seed não repete índice (`23505` se repetisse).
- `class_slug` referencia `content.game_class`; `lineage_slug` referencia `content.skill_lineage`
  (`23503` se apontasse para fora).
- `name`, `skill_point`, `mana_spent`, `delay_ticks`, `affect_time`, `range_tiles` e os demais campos
  respeitam os `CHECK` de `0015`.
- `lineage_slug = NULL` é ausência de vínculo provado, não “common” inventado; 82 linhas ficam nulas.
- O seed não tem `ON CONFLICT`; o runner aplica uma vez por ledger.

## 5. Permissões

Sem `GRANT`/`REVOKE` próprio; vale o default privilege de `0001`. `wyd_game`, `wyd_portal` e
`wyd_read` leem; ninguém escreve em runtime. `wyd_migrator` aplica o `up`/`down`.

## 6. Prova de execução

```sql
SELECT count(*) AS skills FROM content.skill_catalog;                         -- 154
SELECT count(*) AS com_linhagem FROM content.skill_catalog
WHERE lineage_slug IS NOT NULL;                                             -- 72
SELECT count(*) AS cliente_com_linhagem FROM content.skill_catalog
WHERE lineage_slug IS NOT NULL AND skill_index NOT IN (103,104,105);        -- 69
SELECT count(*) AS kersef FROM content.skill_catalog
WHERE skill_index IN (103,104,105);                                         -- 3
SELECT count(*) AS referencia_invalida
FROM content.skill_catalog s
WHERE s.class_slug IS NOT NULL AND NOT EXISTS (
  SELECT 1 FROM content.game_class c WHERE c.slug = s.class_slug
);                                                                           -- 0
```

O `db-test` limpo de 2026-12-03 devolveu 154/72/69/3 e zero referência inválida. O cabeçalho do seed
registra o `sha256` das fontes e a reconferência independente do `SkillData.csv` (151 índices).

## 7. O que este arquivo não decide

- O significado de jogo de cada skill; pertence ao conteúdo/domínio, não ao seed.
- A classe/linhagem das 82 skills sem vínculo; ficam `NULL` até haver fonte.
- O número antigo **63** não é usado para preencher a página; a fonte é a consulta do seed aplicado.
