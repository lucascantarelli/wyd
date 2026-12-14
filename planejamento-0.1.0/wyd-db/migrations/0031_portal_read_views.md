> Pergunta: "quais views o `0031_portal_read_views.sql` cria para o portal e quem lê?"
> Público: desenvolvimento do portal, arquitetura e segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0031_portal_read_views.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0031` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0031_portal_read_views.sql` |
| Schema | `portal` (2 views) |
| Posição | 31 de 38 (`V`) |
| Depende de | `0005`/`0006` (`game.account`, `game.character`), `0010` (`game.guild`, `game.guild_member`) e `0023` (`game.v_live_session`) |
| É dependência de | `0032` (o resto da leitura do portal) e `0033`/`0036` (`GRANT` do gateway) |
| Tabelas criadas | 0 |
| Views criadas | 2 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0031_portal_read_views` (`V`, linha 1). Vale o nome do arquivo, `0031_portal_read_views.sql`.

## 2. O que o `up` cria

| View | Entrega |
|---|---|
| `portal.v_home_stats` | três contagens da home: personagens vivos, contas ativas e sessões vivas |
| `portal.v_ranking` | ranking público: id, nome, classe, nível, EXP e nome da guilda |

- As duas views vivem em `portal` e correm com os direitos do dono (`wyd_migrator`). Por isso o BFF lê contagem e ranking **sem** `USAGE` em `game`, que `wyd_portal` não tem (`P-17`).
- `v_home_stats` não expõe tabela interna do jogo: só contagens.
- `v_ranking` não traz e-mail, IP nem id de conta.

## 3. Permissões

```sql
GRANT SELECT ON portal.v_home_stats, portal.v_ranking TO wyd_portal, wyd_read;
```

`wyd_admin` recebe as duas em `0033`.

## 4. O `down`

O `down` derruba `portal.v_ranking` e depois `portal.v_home_stats`. Não há tabela a derrubar.

## 5. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM pg_views WHERE schemaname = 'portal';` antes e depois: a diferença é 2.
2. `SET ROLE wyd_portal; SELECT * FROM portal.v_home_stats;` → 1 linha.
3. `SET ROLE wyd_portal; SELECT * FROM game.character;` → `42501` (o portal continua sem `USAGE` em `game`).
4. `SET ROLE wyd_read; SELECT * FROM portal.v_ranking;` → funciona; `INSERT` → `42501`.

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Filtro de ranking (por nível, guilda, temporada) | `wyd-portal`; a view só recorta o que mostra |
| Cache e atualização da home | `wyd-admin` |
| Ficha pública, armaria e conta | `0032_portal_game_read_views.sql` |
| Leitura pelo gateway | `0033_gateway_read_grants.sql` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
