# 0020 — seed do mundo

> Pergunta: "o que o `0020_seed-world.sql` escreve, e onde entram as 4 cidades que não têm dataset de
> conteúdo?"
> Público: quem escreve o seed, a curadoria de conteúdo e quem revisa a série
> Dono: equipe do `wyd-db`
> Base: `plano-migrations.md` §4; `0020_seed_world.sql`; `0019_content_world.md`;
> `0011_game_economy.md`; `migrations-checklist.md` §2 e §5
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03)

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0020` |
| Arquivo | `crates/wyd-db/migrations/0020_seed_world.sql` |
| Schema | `content` + uma escrita fixa em `game.city` |
| Posição | 20 de 35 |
| Depende de | `0019_content_world.sql` (12 tabelas de mundo), `0011_game_economy.sql` (`game.city`), `0013`/`0014`/`0018` (taxonomia, item e skill usados em loja/recompensa) |
| É dependência de | `0027` (NPCs do Campo usam `npc_definition`), leitura de mundo pelo servidor |
| Objetivo | carregar templates, NPCs, lojas, níveis, regiões, zonas e as 4 cidades fixas |

O `up` é o arquivo versionado; o `down` apaga as linhas na ordem inversa. A página não replica as
~15 mil linhas, mas registra as contagens medidas e as decisões de exclusão.

## 2. O que o seed escreve (`V`, 2026-12-03)

| Tabela | Linhas | Papel |
|---|---:|---|
| `content.npc_template` | 1.983 | blobs de template (um por `sha256`) |
| `content.npc_definition` | 6.100 | NPCs do snapshot 7662 |
| `content.npc_shop_item` | 6.704 | slots de loja |
| `content.level_item` | 159 | itens por nível |
| `content.guard_spawn` | 5 | spawns de guarda |
| `content.guard_spawn_reward` | 27 | recompensas de guarda |
| `content.mob_merc` | 1 | mercador |
| `content.game_setting` | 25 | parâmetros do `gameconfig` |
| `content.game_matrix` | 20 | matrizes do `gameconfig` |
| `content.region` | 52 | regiões |
| `content.world_item_seed` | 0 | fora: 49 linhas sem `map_id` na fonte |
| `content.guild_zone` | 5 | zonas de guilda |
| `content.content_source` | 12 | proveniência |
| `game.city` | 4 | Armia, Azran, Erion, Noatun |
| **Total** | **15.097** | 15.081 de conteúdo + 12 de fonte + 4 cidades |

A tabela `content.npc_definition` fecha a série com **6.111** linhas: 6.100 deste seed + 11 do Campo
de Treinamento em `0027`. O `0020` sozinho grava 6.100; o total de 6.111 não deve ser atribuído a ele.

## 3. Decisões de exclusão e as 4 cidades

- **49 `world_item_seed` ficam fora** porque o seed canônico não tem `map_id` e o histórico não publica
  `WorldItem.txt`; gravar item de chão sem mapa seria inventar localização.
- **21 `item_index` de loja são slots vazios no `item-list.json`**, mas as 175 linhas que os usam ficam
  nos mesmos slots: o servidor não as ignora e removê-las mudaria 53 lojas. Não são registradas no
  catálogo como itens novos.
- **2 `level_item` do item 3751** ficam fora porque o slot 3751 está vazio no cliente; 159 de 161.
- **4 cidades** entram em `game.city` por `Q-M34-3`: `armia`, `azran`, `erion` e `noatun` (capital),
  com `tax_rate_bps = 1000`. `map_id` é `NULL` porque o cliente 7662 não publica o mapa; `region_id`
  não existe no schema novo.
- O seed **não** grava `content_version`; a linha única é selada por `0027` em 7.

## 4. Ordem, dependências e rollback

O `up` insere proveniência/templates → NPCs → lojas/níveis → guardas/mercador → configuração/matriz →
regiões → itens de chão (vazio) → zonas → cidades. O `down` é exato:

```sql
DELETE FROM game.city;
DELETE FROM content.guild_zone;
DELETE FROM content.region;
DELETE FROM content.game_matrix;
DELETE FROM content.game_setting;
DELETE FROM content.mob_merc;
DELETE FROM content.guard_spawn_reward;
DELETE FROM content.guard_spawn;
DELETE FROM content.level_item;
DELETE FROM content.npc_shop_item;
DELETE FROM content.npc_definition;
DELETE FROM content.npc_template;
DELETE FROM content.content_source;
```

O `down` de `0027` remove antes os 11 NPCs 6301–6311; o `down` de `0020` remove os 6.100. O ciclo
`up → down → up` foi provado no runner em 2026-12-03 (35 migrations, ledger 0 após o `down`).

## 5. Contratos e invariantes

- `npc_template.sha256` é a identidade do blob; 1.991 nomes de origem viram 1.983 templates porque 8
  nomes são aliases do mesmo blob de 816 B.
- `npc_definition.template_name` referencia `npc_template.name`; as 11 linhas de `0027` usam templates
  já existentes.
- `npc_shop_item.item_index` referencia `item_catalog`; os 21 slots vazios usam placeholders que o
  servidor aceita por índice, sem inventar item.
- `level_item.item_index` e `region`/`guild_zone` respeitam as FKs/CHECKs de `0019`.
- `game.city` usa código único; as 4 linhas têm `tax_rate_bps` válido e `map_id` nulo.
- O seed não tem `ON CONFLICT`; o runner aplica uma vez por ledger.

## 6. Permissões

Sem `GRANT`/`REVOKE` próprio; vale o default privilege de `0001`. `wyd_game`, `wyd_portal` e
`wyd_read` leem; ninguém escreve em runtime. `game.city` é escrita fixa no `up`/`down`, não uma
permissão de runtime.

## 7. Prova de execução

```sql
SELECT 'npc_template' AS tabela, count(*) FROM content.npc_template
UNION ALL SELECT 'npc_definition', count(*) FROM content.npc_definition
UNION ALL SELECT 'npc_shop_item', count(*) FROM content.npc_shop_item
UNION ALL SELECT 'level_item', count(*) FROM content.level_item
UNION ALL SELECT 'region', count(*) FROM content.region
UNION ALL SELECT 'guild_zone', count(*) FROM content.guild_zone
UNION ALL SELECT 'content_source', count(*) FROM content.content_source
UNION ALL SELECT 'city', count(*) FROM game.city;
-- 1983 / 6111 (6100 de 0020 + 11 de 0027) / 6704 / 159 / 52 / 5 / 12 / 4
```

O `db-test` limpo de 2026-12-03 devolveu 1.983 templates, 6.111 NPCs totais, 6.704 lojas, 159 níveis,
52 regiões, 5 zonas, 12 fontes e 4 cidades. Após o `down`, todas as tabelas de `0020` ficam vazias e
`game.city` perde as 4 linhas.

## 8. O que este arquivo não decide

- A localização dos 49 itens de chão sem `map_id`; ficam fora até a fonte aparecer.
- A categoria dos 21 slots vazios de loja; são placeholders do cliente, não itens novos.
- O `map_id` das 4 cidades; o cliente 7662 não o publica.
- O conteúdo de `content_version`; a linha pertence ao `0027`.
