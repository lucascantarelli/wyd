> Pergunta: "quais views o `0032_portal_game_read_views.sql` cria para o portal ler `game`, e quem lê cada uma?"
> Público: desenvolvimento do portal e do admin, arquitetura e segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0032_portal_game_read_views.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0032` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0032_portal_game_read_views.sql` |
| Schema | `portal` (10 views) |
| Posição | 32 de 38 (`V`) |
| Depende de | `0005`/`0006`/`0009`/`0011` (`game.account`, `character`, `character_item`, `account_wallet`, `account_ledger`, `server_channel`), `0010` (`game.guild`), `0023` (views de `game`), `0031` (home e ranking) |
| É dependência de | `0033` e `0036` (`GRANT` do gateway) |
| Tabelas criadas | 0 |
| Views criadas | 10 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0032_portal_game_read_views` (`V`, linha 1). Vale o nome do arquivo, `0032_portal_game_read_views.sql`.

## 2. O que o `up` cria

| View | Entrega | Quem lê |
|---|---|---|
| `portal.v_character_armory` | retrato público do personagem, com guilda e papel | `wyd_portal`, `wyd_read` |
| `portal.v_character_equipment` | equipamento dos slots 0–15 | `wyd_portal`, `wyd_read` |
| `portal.v_character_skill` | skill aprendida com `category` | `wyd_portal`, `wyd_read` |
| `portal.v_character` | personagem sem estado de jogo, com `deleted_at` | `wyd_portal`, `wyd_read` |
| `portal.v_character_item` | item do personagem, **com** a mochila (mercado e armaria) | `wyd_portal`, `wyd_read` |
| `portal.v_server_channel` | canal, host, estado, manutenção e papel | `wyd_portal`, `wyd_read` |
| `portal.v_admin_stats` | contas, personagens e sessões numa linha (painel) | `wyd_portal`, `wyd_read` |
| `portal.v_account` | conta do jogador: sem hash, PIN, token e sessão | só `wyd_portal` |
| `portal.v_account_wallet` | saldo de moeda | só `wyd_portal` |
| `portal.v_account_ledger` | conta do extrato | só `wyd_portal` |

`login` e `last_login_at` são pessoais: por isso `v_account` não vai para `wyd_read`.

## 3. Permissões

```sql
GRANT SELECT ON portal.v_character_armory, portal.v_character_equipment, portal.v_character_skill,
    portal.v_character, portal.v_character_item, portal.v_server_channel, portal.v_admin_stats
    TO wyd_portal, wyd_read;

GRANT SELECT ON portal.v_account, portal.v_account_wallet, portal.v_account_ledger TO wyd_portal;
```

`wyd_portal` continua **sem** `USAGE` em `game`: a leitura passa só por estas views.

## 4. O `down`

O `down` derruba as 10 views na ordem inversa da criação, de `v_admin_stats` a `v_character_armory`.

## 5. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM pg_views WHERE schemaname = 'portal';` antes e depois: a diferença é 10.
2. `SET ROLE wyd_read; SELECT * FROM portal.v_account;` → `42501`.
3. `SET ROLE wyd_read; SELECT * FROM portal.v_character;` → funciona.
4. `SET ROLE wyd_portal; SELECT * FROM portal.v_account_wallet;` → funciona.
5. `SET ROLE wyd_read; SELECT * FROM portal.v_character_item;` → funciona e mostra slots acima de 15.
6. `SET ROLE wyd_portal; UPDATE portal.v_account SET status = 'blocked';` → `42501` (view não dá escrita; a escrita é do admin).

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Regra de exibição de personagem apagado | `wyd-portal`; a view entrega `deleted_at` |
| Escrita de conta, CMS e mercado pelo gateway | `0036_portal_gateway.sql` |
| Leitura do gateway | `0033_gateway_read_grants.sql` |
| Paginação e filtros da API | `wyd-admin` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
