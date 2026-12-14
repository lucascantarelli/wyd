> Pergunta: "o que o arquivo `0033_gateway_read_grants.sql` concede ao `wyd_admin` e como eu reverto?"
> Público: desenvolvimento do admin e do portal, segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0033_gateway_read_grants.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0033` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0033_gateway_read_grants.sql` |
| Schema | `portal` e `content` (sem objeto criado) |
| Posição | 33 de 38 (`V`) |
| Depende de | `0024` (`portal.news`, `guide`, `launcher_release`), `0031`/`0032` (views de `portal`), `0013`–`0019` (catálogo) |
| É dependência de | nada na série |
| Tabelas criadas | 0 |
| Views criadas | 0 |
| Objetos criados | 0 — só `GRANT` |

O cabeçalho do `.sql` ainda diz `0033_gateway_read_grants` (`V`, linha 1). Vale o nome do arquivo, `0033_gateway_read_grants.sql`.

## 2. O que o `up` concede

A decisão `G1` faz do `wyd-admin` o caminho único de leitura do portal público. Ele já tinha `USAGE` em `game` e `ops` desde `0026`; faltavam `portal` e `content`.

| Objeto | Privilégio |
|---|---|
| schema `portal`, schema `content` | `USAGE` |
| `portal.news`, `portal.guide`, `portal.launcher_release` | `SELECT` |
| `portal.v_home_stats`, `v_ranking`, `v_character_armory`, `v_character_equipment`, `v_character_skill` | `SELECT` |
| `content.item_catalog`, `v_item_sheet`, `map_definition`, `teleport_route`, `skill_catalog`, `skill_lineage`, `item_effect` | `SELECT` |

O papel continua **sem** `INSERT`/`UPDATE` em `portal`: escrita de CMS e de conta é do `wyd_portal` (`0036`).

## 3. O `down`

O `down` revoga só o que este arquivo concedeu, na ordem inversa, incluindo o `USAGE` dos dois schemas. O `USAGE` de `game`/`ops` e os privilégios de `0026` continuam.

## 4. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT has_schema_privilege('wyd_admin', 'portal', 'USAGE');` → `true` depois do arquivo.
2. `SET ROLE wyd_admin; SELECT title FROM portal.news;` → funciona (0 ou mais linhas).
3. `SET ROLE wyd_admin; INSERT INTO portal.news...` → `42501`.
4. `SET ROLE wyd_admin; SELECT * FROM content.map_definition;` → funciona.
5. Aplicar o `down` e repetir 1 → `false`.

## 5. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Criação do papel `wyd_admin` | provisionamento (`ADR-DB-0001`) |
| Escrita no portal | `0036_portal_gateway.sql` e `0037_portal_consent_rotacao.sql` |
| Quais rotas leem quais objetos | `wyd-admin` |
| Cache da leitura pública | `wyd-admin` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
