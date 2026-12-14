> Pergunta: "o que o arquivo `0019_content_maps.sql` cria, o que ele não decide e como eu reverto?"
> Público: desenvolvimento e arquitetura de schema
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0019_content_maps.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0019` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0019_content_maps.sql` |
| Schema | `content` (2 tabelas) |
| Posição | 19 de 38 (`V`) |
| Depende de | `0016` (`content.region`, `content.npc_definition`), `0014` (`content.item_catalog`), `0001` |
| É dependência de | `0021` (`content.quest_step`) e o atlas do portal |
| Tabelas criadas | 2 |
| Índices criados | 4 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0019_content_maps` (`V`, linha 1). Vale o nome do arquivo, `0019_content_maps.sql`.

## 2. O que o `up` cria

| Tabela | Guarda |
|---|---|
| `map_definition` | mapa por `map_id` (chave natural do cliente), nome, região, sinalizadores de PvP, área segura e dungeon |
| `teleport_route` | rota de teleporte por coordenada de origem e destino, com NPC, preço, nível e item exigido |

Índices: `ix_map_definition_region` (parcial), `ix_teleport_route_npc` (parcial), `ix_teleport_route_item` (parcial) e `ix_teleport_route_destino`.

## 3. Contratos que o arquivo fixa

- `map_definition.region_id` é nulo enquanto o mapa não tiver retângulo em `content.region`; a FK não permite `CASCADE`.
- `teleport_route` tem único `NULLS NOT DISTINCT` em origem, destino e `npc_id`: dois NPCs podem oferecer o mesmo par, o mesmo NPC não repete a rota.
- Apagar o NPC da rota põe `npc_id` em `NULL` (`ON DELETE SET NULL`); a rota e o destino continuam válidos.
- Preço (`coin`) é do personagem, não da carteira da conta; `coin >= 0` e `req_level >= 1`.
- Coordenada fica entre 0 e 32767. O teto 4095 é regra do loader do cliente, não do banco.
- `req_item_index`, quando existe, fica entre 0 e 32767.

## 4. O `down`

O `down` derruba `teleport_route` e depois `map_definition`, sem `CASCADE`.

## 5. Permissões

Nenhum `GRANT`/`REVOKE`: o default privilege de `0001` cobre `SELECT` em `content`.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'content';` antes e depois: a diferença é 2.
2. Inserir duas rotas com o mesmo par e `npc_id` nulo → a segunda devolve `23505` (o único trata nulos como iguais).
3. `INSERT` em `teleport_route` com `to_map_id` inexistente → `23503` em `fk_teleport_route_destino`.
4. `DELETE` no NPC citado por uma rota → a rota continua, com `npc_id` nulo.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Quais mapas e rotas existem | seed do `wyd-db` |
| Regra de caminhada, colisão e passo | `wyd-sim`; o banco guarda ponto, não caminho |
| Agrupamento de mapas em "mundo" | `wyd-core`; não há coluna de mundo aqui |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
