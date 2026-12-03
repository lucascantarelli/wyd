# 0016 — seed da taxonomia

> Pergunta: "o que o `0016_seed_taxonomy.sql` escreve, e quais valores de taxonomia o restante da
> série pode referenciar?"
> Público: quem escreve o seed, a curadoria de conteúdo e quem revisa a série
> Dono: equipe do `wyd-db`
> Base: `plano-migrations.md` §4; `0016_seed_taxonomy.sql`; `0013_content_taxonomy.md`;
> `migrations-checklist.md` §2 e §5
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03)

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0016` |
| Arquivo | `crates/wyd-db/migrations/0016_seed_taxonomy.sql` |
| Schema | `content` |
| Posição | 16 de 35 |
| Depende de | `0013_content_taxonomy.sql` (tabelas `game_system`, `game_class`, `skill_lineage` e `item_kind`) |
| É dependência de | `0017` (`item_kind`), `0018` (`game_class`/`skill_lineage`), `0020` e `0027` (taxonomia referenciada) |
| Objetivo | popular os quatro vocabulários de taxonomia com os valores medidos do cliente 7662 |

O `up` é o arquivo versionado; a página não copia as 55 linhas de `INSERT`, mas registra cada tabela,
a contagem e o conjunto de valores que o seed grava.

## 2. O que o seed escreve (`V`, 2026-12-03)

| Tabela | Linhas | Papel |
|---|---:|---|
| `content.game_system` | 20 | sistemas de conteúdo |
| `content.game_class` | 6 | classes jogáveis |
| `content.skill_lineage` | 13 | linhagens de skill |
| `content.item_kind` | 16 | categorias de item |
| **Total** | **55** | quatro vocabulários |

Contagem medida com `SELECT count(*)` em cada tabela do `db-test` limpo; o seed não cria tabela nem
altera schema. O cabeçalho do `.sql` registra a fonte (`sha256` do staging) e o comando `awk`+`psql`.

## 3. Valores gravados

- **Sistemas (20):** `armazem`, `castelo`, `combate`, `craft`, `diaria`, `donate`, `drop`, `evento`,
  `guerra_guilda`, `guilda`, `loja`, `mix`, `montaria`, `mundo`, `progressao`, `quest`, `refino`,
  `reino`, `replecao`, `teleporte`.
- **Classes (6):** `arch`, `beastmaster`, `common`, `foema`, `huntress`, `transknight`.
- **Linhagens (13):** `black_magic`, `capture`, `common`, `elemental`, `evocation`, `faith`,
  `magic_sword`, `nature`, `special_magic`, `survival`, `trade`, `trans`, `white_magic`.
- **Categorias de item (16):** `accessory`, `ammo`, `armor`, `boots`, `cash`, `cloak`, `consumable`,
  `container`, `cosmetic`, `gloves`, `helmet`, `material`, `misc`, `quest`, `shield`, `weapon`.

Campos do legado sem coluna no schema novo (`category`, `description`, `role`, `slot`, `class_code`)
ficam fora; não são inventados no seed.

## 4. Ordem, dependências e rollback

O `up` insere primeiro os sistemas, depois classes, linhagens e categorias. O `down` é o inverso
exato e apaga só estas linhas:

```sql
DELETE FROM content.item_kind;
DELETE FROM content.skill_lineage;
DELETE FROM content.game_class;
DELETE FROM content.game_system;
```

O `down` roda antes do `down` de `0013`; nenhuma linha de outro seed é apagada por este arquivo. O
ciclo `up → down → up` foi provado no runner em 2026-12-03 (35 migrations, ledger 0 após o `down`).

## 5. Contratos e invariantes

- As chaves naturais são `slug`; o seed não usa `id` sintético.
- `item_kind.slug` é a FK de `content.item_catalog.kind_slug` (`0014`); `0017` referencia 1.688
  linhas com categoria e deixa 1.532 com `kind_slug = NULL`, sem inventar categoria.
- `skill_lineage.slug` e `game_class.slug` são as FKs de `content.skill_catalog` (`0015`).
- O seed não tem `ON CONFLICT`: a série é linear e o runner aplica cada arquivo uma vez por ledger.

## 6. Permissões

O arquivo não tem `GRANT`/`REVOKE`; herda o default privilege de `0001_bootstrap`. Efeito:
`wyd_game`, `wyd_portal` e `wyd_read` leem; ninguém escreve em runtime. O seed é aplicado pelo papel
`wyd_migrator` no `up` e no `down`.

## 7. Prova de execução

```sql
-- depois de aplicar 0016 (e antes dos seeds que usam a taxonomia)
SELECT 'game_system' AS tabela, count(*) FROM content.game_system
UNION ALL SELECT 'game_class', count(*) FROM content.game_class
UNION ALL SELECT 'skill_lineage', count(*) FROM content.skill_lineage
UNION ALL SELECT 'item_kind', count(*) FROM content.item_kind
ORDER BY tabela;
-- 20 / 6 / 13 / 16
```

O `db-test` limpo de 2026-12-03 devolveu 20, 6, 13 e 16; após o `down`, as quatro tabelas voltam a
zero linhas, sem tocar nas tabelas de `0013`.

## 8. O que este arquivo não decide

- Não decide a semântica de cada sistema/classe/linhagem; ela pertence aos documentos de domínio.
- Não cria categoria para item sem `kind_slug`; a ausência é dado do cliente e está declarada no
  `0017`/`0014`.
- Não altera a ordem da série nem o `SCHEMA_VERSION`; é seed, não DDL.
