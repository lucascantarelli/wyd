> Pergunta: "que privilégios o `0026_admin_grants.sql` dá ao `wyd_admin` e como eu reverto?"
> Público: desenvolvimento, segurança e operação
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0026_admin_grants.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0026` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0026_admin_grants.sql` |
| Schema | `game` e `ops` (sem objeto criado) |
| Posição | 26 de 38 (`V`) |
| Depende de | `0001` (papéis e schemas), `0002` (`ops.audit_log`), `0005` (`game.account_*`), `0006`/`0007`/`0009`/`0011` (`game.character`, `session`, `character_item`, `city`, `item_price`, `server_channel`) |
| É dependência de | `0036` (o gateway soma escrita em `portal` e `ops`) |
| Tabelas criadas | 0 |
| Objetos criados | 0 — só `GRANT` |

O `down` do arquivo ainda diz "Reversão de 0032" (`V`, linha 22): resto da numeração anterior. Vale o número `0026`.

## 2. O que o `up` concede

| Objeto | Privilégio |
|---|---|
| schema `game`, schema `ops` | `USAGE` |
| `game.account_moderation` | `SELECT`, `INSERT`, `UPDATE` |
| `game.account_wallet` | `SELECT`, `UPDATE` |
| `game.account_ledger` | `SELECT`, `INSERT` |
| `game.server_channel` | `SELECT`, `UPDATE` |
| `game.session` | `SELECT`, `UPDATE` |
| `game.city` | `SELECT`, `UPDATE` |
| `game.item_price` | `SELECT`, `UPDATE` |
| `game.character_item` | `SELECT`, `INSERT`, `DELETE` |
| `game.character` | `SELECT` |
| `ops.audit_log` | `INSERT` e `SELECT (id)` |

- `game.character_item` é a única tabela em que o admin tem `DELETE`: é a custódia de item do mercado, que tira o item da mochila e devolve na mesma transação (`M31`).
- Em `ops.audit_log` o admin só escreve e lê a coluna `id`, para correlacionar o ato com a trilha.
- Não há escrita em `game.account` neste arquivo; ela entra em `0030`.

## 3. O `down`

O `down` revoga cada privilégio na ordem inversa, inclusive o `USAGE` dos dois schemas. Não derruba objeto: o arquivo não cria nenhum.

## 4. Permissões que continuam de fora

- `INSERT`, `UPDATE` e `DELETE` em `game.character`: não concedidos.
- `UPDATE` e `DELETE` em `game.account_ledger`: não concedidos; lançamento é imutável.
- Qualquer escrita em `content`: não concedida aqui.
- `USAGE` em `portal`: só em `0033`.

## 5. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SET ROLE wyd_admin; SELECT count(*) FROM game.character;` → funciona.
2. `SET ROLE wyd_admin; UPDATE game.character SET level = 1;` → `42501`.
3. `SET ROLE wyd_admin; DELETE FROM game.character_item WHERE false;` → funciona (privilégio presente, nenhuma linha afetada).
4. `SET ROLE wyd_admin; SELECT * FROM ops.audit_log;` → `42501` (só a coluna `id`).
5. Aplicar o `down` e repetir 1 → `42501` em `game.character`.

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Quem é `wyd_admin` (papel do cluster) | provisionamento (`db/roles.sql`, `ADR-DB-0001`) |
| Escrita de conta de jogo | `0030_admin_conta.sql` |
| Escrita em `portal` e em `ops` pelo gateway | `0036_portal_gateway.sql` |
| Regra de negócio de cada rota | `wyd-admin` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
