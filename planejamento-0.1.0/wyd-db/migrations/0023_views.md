> Pergunta: "quais views o `0023_views.sql` cria, quem lê cada uma e como eu reverto?"
> Público: desenvolvimento, arquitetura e segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0023_views.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0023` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0023_views.sql` |
| Schema | `game`, `portal` e `content` (6 views) |
| Posição | 23 de 38 (`V`) |
| Depende de | `0003` (`portal.person`), `0006`/`0007` (`game.character`, `game.session`), `0009` (`game.character_item`), `0010` (`game.guild`, `game.guild_member`), `0014` (`content.item_catalog`), `0015` (`game.character_skill`) |
| É dependência de | `0032` (as views de `portal` leem as de `game` criadas aqui) |
| Tabelas criadas | 0 |
| Views criadas | 6 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0023_views` (`V`, linha 1). Vale o nome do arquivo, `0023_views.sql`.

## 2. O que o `up` cria

| View | Entrega |
|---|---|
| `game.v_live_session` | sessão viva: conta, personagem, grupo, canal, versão de cliente e datas; sem IP e sem e-mail |
| `portal.v_person_identity` | identidade mínima da pessoa para o jogo: `id`, `role`, `status` |
| `game.v_character_armory` | retrato público do personagem com guilda e papel, sem dado de conta |
| `game.v_character_equipment` | equipamento dos slots 0–15; a mochila (16–79) fica fora |
| `game.v_character_skill` | skill aprendida, com `category` derivada de `skill_index / 64` |
| `content.v_item_sheet` | ficha pública de item: sem `base_price` e sem `name_fold` |

- `v_live_session` usa `LEFT JOIN` com `character` porque a sessão nasce no handshake, antes da escolha de personagem.
- `v_person_identity` existe para que o jogo não leia `portal.person` diretamente (`P-17`).
- `v_item_sheet` declara `stat_source = 'effect_names'` porque dano e alcance ainda não têm captura.

## 3. Permissões

O arquivo **não** tem `GRANT`/`REVOKE`. View no PostgreSQL não dá acesso à tabela por baixo: o `GRANT` de leitura é decisão de outro arquivo (`0031`, `0032`, `0033`). Sem `GRANT`, a view não é legível pelos papéis de leitura.

## 4. O `down`

O `down` derruba as 6 views antes das tabelas que elas leem: `content.v_item_sheet`, `game.v_character_skill`, `game.v_character_equipment`, `game.v_character_armory`, `game.v_live_session` e `portal.v_person_identity`.

## 5. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM pg_views WHERE schemaname IN ('game', 'portal', 'content');` antes e depois: a diferença é 6.
2. `SELECT * FROM game.v_live_session;` mostra só sessão aberta (`released_at IS NULL`).
3. `SELECT * FROM game.v_character_equipment WHERE slot > 15;` → 0 linhas.
4. `SET ROLE wyd_portal; SELECT * FROM game.v_live_session;` → `42501` até o `GRANT` de `0031`/`0032`.
5. Aplicar o `down` e repetir 1.

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Quem lê cada view | `0031`, `0032` e `0033`, que trazem os `GRANT` |
| Filtro de conta, staff e painel | `0032_portal_game_read_views.sql` |
| Cálculo de dano e alcance do item | runtime; a view só declara a origem |
| Paginação e ordenação da API | `wyd-portal`/`wyd-admin` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
