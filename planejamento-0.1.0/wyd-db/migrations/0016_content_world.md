> Pergunta: "o que o arquivo `0016_content_world.sql` cria, o que ele não decide e como eu reverto?"
> Público: desenvolvimento e arquitetura de schema
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0016_content_world.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0016` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0016_content_world.sql` |
| Schema | `content` (13 tabelas) |
| Posição | 16 de 38 (`V`) |
| Depende de | `0001` (schema, `ops.fn_set_updated_at`, default privileges), `0010` (`content.guild_zone` é citada por lá), `0013` (`content.fn_fold`, `item_catalog`), `0014` (`item_catalog`) |
| É dependência de | `0019` (`content.map_definition` usa `content.region`), `0021` (`content.quest_step` usa `map_definition`), `0022` (`game.character_quest` usa `content.quest`) |
| Tabelas criadas | 13 |
| Índices criados | 6 (1 único parcial, 5 comuns) |
| Triggers criados | 5 |

O cabeçalho do `.sql` ainda diz `0016_content_world` (`V`, linha 1): é resto da numeração anterior. Vale o nome do arquivo, `0016_content_world.sql`.

## 2. O que o `up` cria

Mundo do cliente em 13 tabelas de `content`:

| Tabela | Guarda |
|---|---|
| `content_source` | proveniência do insumo: caminho, `sha256`, tamanho, contagem de linhas, autor e transformação |
| `npc_template` | template de NPC por nome de arquivo, tamanho declarado, hash e codificação de origem |
| `npc_definition` | NPC: código do insumo (`id`), `slug`, template, mapa, posição, rota e bloco de gerador |
| `npc_shop_item` | item de loja de NPC por `npc_id` e `slot`, com três pares efeito/valor |
| `level_item` | item de nível por classe e nível (`LevelItem.txt`) |
| `guard_spawn` | NPC guardião por `guard_index` |
| `guard_spawn_reward` | exigência de item do guardião, em array posicional de 8 números |
| `mob_merc` | mercador por `generator_index`, com tempos de renovação e renascimento |
| `game_setting` | configuração efetiva do servidor (`gameconfig.txt`), por `section` e `key` |
| `game_matrix` | matrizes do `gameconfig`, na ordem do arquivo |
| `region` | retângulo de PvP/siege (`Regions.txt`), com `name_fold` gerado |
| `world_item_seed` | item no chão por mapa e posição |
| `guild_zone` | definição de zona de guilda por `clan` e `zone` |

Índices: `ux_npc_definition_gerador` (único parcial, um NPC por posição de gerador), `ix_npc_definition_mapa`, `ix_npc_definition_template`, `ix_guard_spawn_npc`, `ix_level_item_classe` e `ix_region_name_fold`.

Triggers de `updated_at`: `npc_definition`, `game_setting`, `region`, `world_item_seed` e `guild_zone`.

## 3. Contratos que o arquivo fixa

- `content_source` exige `sha256` em 64 hexadecimais e `size_bytes > 0`.
- `npc_template.source_size` aceita só `756`, `816` ou `920`; o comentário do arquivo registra que 222 linhas de referência declaram tamanho errado (`H`).
- `npc_definition.id > 0`; `slug` segue `^[a-z][a-z0-9_]{1,63}$`; `generator_data` é objeto JSONB.
- `npc_shop_item.item_index > 0`, sem FK para `item_catalog`: 22 casos do insumo citam índice que o catálogo não tem, um deles negativo (`H`).
- `guard_spawn_reward.req_values` exige exatamente 8 posições e nenhum `NULL`.
- `region` tem único no retângulo inteiro, não no nome: nome repetido é legítimo.
- `world_item_seed` tem único em `(map_id, pos_x, pos_y, item_index)`, que dá idempotência ao seed.
- `map_id` de `npc_definition` e `world_item_seed` fica entre 0 e 255; coordenada entre 0 e 32767.

## 4. O `down`

O `down` derruba as 13 tabelas em ordem inversa, sem `CASCADE`. O comentário do arquivo avisa que o dado se perde: o `up` recria a estrutura, não o conteúdo.

## 5. Permissões

Nenhum `GRANT`/`REVOKE` novo: vale o default privilege de `0001`, que dá `SELECT` em `content` aos três papéis de leitura. Ninguém escreve em runtime.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'content';` antes e depois do arquivo: a diferença é 13.
2. `SELECT count(*) FROM pg_trigger WHERE tgrelid IN ('content.npc_definition'::regclass, 'content.game_setting'::regclass, 'content.region'::regclass, 'content.world_item_seed'::regclass, 'content.guild_zone'::regclass) AND NOT tgisinternal;` → 5.
3. `INSERT` em `npc_template` com `source_size = 800` → `23514`.
4. Aplicar o `down` e repetir 1: a diferença volta a zero.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| As linhas de cada tabela (mundo, NPC, loja, matriz) | seed do `wyd-db`; o arquivo não tem `INSERT` |
| Semântica dos blocos `generator_data` e `items` (JSONB) | futuro decodificador; hoje `H` |
| Correspondência entre `class_id` 0–3 de `level_item` e `content.game_class.slug` | curadoria do seed (`H`) |
| Estado mutável de guerra de guilda (`charge_guild`, `tax_vault`) | lote de `game` (`0022`) |
| FK de `npc_shop_item.item_index` para o catálogo | migração aditiva, com a decisão do índice faltante; a decisão de 2026-12-21 (`lacunas.md` §9) mantém `npc_shop_item` como fonte única da oferta (lista exibida para NPC com `merchant IN (1,19)`; só `merchant = 1` compra/vende) e não cria `game.npc_shop` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
