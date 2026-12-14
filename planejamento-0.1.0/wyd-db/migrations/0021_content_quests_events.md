> Pergunta: "o que o arquivo `0021_content_quests_events.sql` cria, o que ele não decide e como eu reverto?"
> Público: desenvolvimento e arquitetura de schema
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0021_content_quests_events.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0021` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0021_content_quests_events.sql` |
| Schema | `content` (6 tabelas) |
| Posição | 21 de 38 (`V`) |
| Depende de | `0013` (`content.game_class`), `0019` (`content.map_definition`), `0014` (`content.item_catalog`), `0001` |
| É dependência de | `0022` (`game.character_quest`, `game.event_participation`, `game.arena_match`) |
| Tabelas criadas | 6 |
| Índices criados | 4 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0021_content_quests_events` (`V`, linha 1). Vale o nome do arquivo, `0021_content_quests_events.sql`.

## 2. O que o `up` cria

| Tabela | Guarda |
|---|---|
| `quest` | definição de quest: código, nome, tipo, nível mínimo, classe, repetição, espera e pré-requisitos |
| `quest_step` | passo da quest: objetivo, alvo, contagem e posição |
| `quest_reward` | recompensa por tipo (`item`, `gold`, `exp`, `fame`, `skill_point`) |
| `world_event` | evento de mundo: código, nome e tipo |
| `event_schedule` | agenda do evento: dia da semana, minuto de início, duração e fuso |
| `arena` | definição de arena: tipo, tamanho de time, rounds, duração, respawn e nível mínimo |

Índices: `ix_quest_kind_nivel`, `ix_quest_classe` (parcial), `ix_quest_step_mapa` (parcial) e `ix_quest_reward_item` (parcial).

## 3. Contratos que o arquivo fixa

- `quest.code` e `world_event.code` seguem `^[a-z][a-z0-9_]{1,63}$`; a chave é o código legível, sem identidade gerada.
- `quest.requires` é array de códigos, com no máximo 32 posições, sem vazio e sem a própria quest. O array **não** tem FK: a integridade é do seed.
- `quest_step` exige `objective` em `kill`, `collect`, `talk`, `reach`, `refine`, `compose`, `use_item` ou `escort`; em `reach`, mapa e posição são obrigatórios.
- `quest_step.target_id` é polimórfico (mob, item, mapa) e por isso não tem FK.
- `quest_reward` exige item **se e somente se** `kind = 'item'`, com único `NULLS NOT DISTINCT` em `(quest_code, kind, item_index)`.
- `event_schedule` guarda minuto do dia (0–1439), não `TIME`, com fuso explícito; `every_n_weeks` fica entre 1 e 8.
- `arena.min_level` entre 1 e 400; `team_size` entre 1 e 64; `rounds` entre 1 e 9.

## 4. O `down`

O `down` derruba as 6 tabelas em ordem inversa: `arena`, `event_schedule`, `world_event`, `quest_reward`, `quest_step`, `quest`.

## 5. Permissões

Nenhum `GRANT`/`REVOKE`: base seed-only, leitura pelo default privilege de `0001`.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'content';` antes e depois: a diferença é 6.
2. `INSERT` em `quest` com `requires = ARRAY['própria']` e o mesmo `code` → `23514`.
3. `INSERT` em `quest_step` com `objective = 'reach'` e `map_id` nulo → `23514`.
4. `INSERT` em `quest_reward` com `kind = 'gold'` e `item_index` preenchido → `23514`.
5. `INSERT` em `event_schedule` com `start_minute = 1440` → `23514`.
6. Aplicar o `down`: `SELECT to_regclass('content.arena');` → `NULL`.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Quests, eventos e arenas que existem | seed do `wyd-db` |
| Progresso de quest e histórico de evento | `0022_game_quests_events.sql` |
| Avaliação de objetivo e entrega de recompensa | runtime do servidor |
| Calendário real de execução e fuso do processo | `wyd-sim`/`wyd-server`; o banco guarda a agenda |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
