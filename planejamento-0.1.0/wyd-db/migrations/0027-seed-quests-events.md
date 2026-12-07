# 0027 — seed de quests, eventos, arenas e NPCs do Campo

> Pergunta: "o que o `0027_seed_quests_events.sql` escreve, e como ele fecha a `content_version`?"
> Público: curadoria de conteúdo, quem revisa o seed e quem consome quests/eventos/arenas
> Dono: equipe do `wyd-db`
> Base: `plano-migrations.md` §4; `0027_seed_quests_events.sql`; `0026_content_quests_events.md`;
> `0019_content_world.md`; `migrations-checklist.md` §2 e §5
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03)

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0027` |
| Arquivo | `crates/wyd-db/migrations/0027_seed_quests_events.sql` |
| Schema | `content` |
| Posição | 27 de 35 (último seed da série) |
| Depende de | `0026` (`quest`, `quest_step`, `quest_reward`, `world_event`, `event_schedule`, `arena`), `0019`/`0020` (`npc_definition`) |
| É dependência de | `content.content_version` (linha única) e do estado de conteúdo lido pelo servidor |
| Objetivo | carregar o Campo de Treinamento, eventos/agendas, arenas e selar a versão 7 |

O `up` é o arquivo versionado; o `down` apaga as linhas na ordem inversa e remove a linha de versão.

## 2. O que o seed escreve (`V`, 2026-12-03)

| Tabela | Linhas | Conteúdo |
|---|---:|---|
| `content.quest` | 1 | `campo_de_treinamento`, tipo `main`, nível mínimo 1 |
| `content.quest_step` | 4 | objetivos `collect` 451, 452, 453 e 524 |
| `content.quest_reward` | 3 | itens 481, 652 e 682, quantidade 1 |
| `content.world_event` | 3 | `city_war`, `kefra`, `noatun` |
| `content.event_schedule` | 3 | uma agenda por evento |
| `content.arena` | 2 | `arena_real`, `battle_royale` |
| `content.npc_definition` | 11 | IDs 6301–6311, o Campo de Treinamento |
| `content.content_version` | 1 | id 1, versão **7** |

A soma é 28 linhas inseridas/atualizadas; a versão é um `UPSERT` (`ON CONFLICT (id) DO UPDATE`) que
grava `version = 7`, nota “seeds 0016, 0017, 0018, 0020, 0023 e 0027 aplicados” e `applied_at = now()`.

Os 11 NPCs são: 6301 `campo_treinador_1`, 6302 `campo_treinador_2`, 6303 `campo_treinador_3`, 6304
`campo_chefe_treino`, 6305 `campo_unicorn`, 6306 `campo_cabuncle`, 6307 `campo_gremlin_decoy`, 6308
`campo_giant_crill`, 6309 `campo_orc_sniper`, 6310 `campo_orc_warrior` e 6311 `campo_sephira_9`.
Eles ficam fora do snapshot de 6.100 NPCs de `0020`; por isso a tabela final tem 6.111
`npc_definition` depois deste seed.

## 3. Ordem, dependências e rollback

O `up` insere quest → passos → recompensas → eventos → agendas → arenas → NPCs → versão. O `down` é
o inverso exato:

```sql
DELETE FROM content.npc_definition WHERE id BETWEEN 6301 AND 6311;
DELETE FROM content.arena;
DELETE FROM content.event_schedule;
DELETE FROM content.world_event;
DELETE FROM content.quest_reward;
DELETE FROM content.quest_step;
DELETE FROM content.quest;
DELETE FROM content.content_version WHERE id = 1;
```

O `down` de `0027` roda antes do `down` de `0026`/`0020`; os 11 NPCs são removidos por faixa e os
6.100 de `0020` permanecem até o `down` de `0020`. O ciclo `up → down → up` foi provado no runner em
2026-12-03 (35 migrations, ledger 0 após o `down`).

## 4. Contratos e invariantes

- `quest.code` é a chave referenciada por `quest_step`/`quest_reward`; o seed grava as três etapas
  com o mesmo código `campo_de_treinamento`.
- `world_event.code` é referenciado por `event_schedule`; `requires_city = true` só em `noatun`.
- `arena.kind` e `team_size`/`rounds`/`round_ms` respeitam os `CHECK` de `0026`.
- `npc_definition.id` 6301–6311 é a faixa própria do Campo; não colide com os IDs de `0020`.
- `content_version.id = 1` é singleton; o `UPSERT` evita duplicar a linha em reaplicação.
- O seed não inventa `map_id`/coordenadas: os NPCs usam `map_id = 0` e as posições do arquivo.

## 5. Permissões

Sem `GRANT`/`REVOKE` próprio; vale o default privilege de `0001`. `wyd_game`, `wyd_portal` e
`wyd_read` leem; ninguém escreve em runtime. `wyd_migrator` aplica o `up`/`down`.

## 6. Prova de execução

```sql
SELECT 'quest' AS tabela, count(*) FROM content.quest
UNION ALL SELECT 'quest_step', count(*) FROM content.quest_step
UNION ALL SELECT 'quest_reward', count(*) FROM content.quest_reward
UNION ALL SELECT 'world_event', count(*) FROM content.world_event
UNION ALL SELECT 'event_schedule', count(*) FROM content.event_schedule
UNION ALL SELECT 'arena', count(*) FROM content.arena
UNION ALL SELECT 'npc_campo', count(*) FROM content.npc_definition WHERE id BETWEEN 6301 AND 6311
UNION ALL SELECT 'version', version FROM content.content_version;
-- 1 / 4 / 3 / 3 / 3 / 2 / 11 / 7
```

O `db-test` limpo de 2026-12-03 devolveu exatamente 1, 4, 3, 3, 3, 2, 11 e versão 7; após o `down`,
`content.content_version` fica vazia e os 11 NPCs do Campo somem, sem tocar nos 6.100 de `0020`.

## 7. O que este arquivo não decide

- A regra de jogo de cada evento/arena; pertence ao domínio de combate/eventos.
- O `content_version` de uma futura série; esta página só sela a versão 7 desta cadeia.
- A origem dos 11 NPCs fora do snapshot; ela está declarada no cabeçalho do seed e no `0020`.
