> Pergunta: "que privilégios o `0030_admin_conta.sql` dá ao `wyd_admin` para criar conta de jogo, e como eu reverto?"
> Público: desenvolvimento do admin e do portal, segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0030_admin_conta.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0030` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0030_admin_conta.sql` |
| Schema | `game` (sem objeto criado) |
| Posição | 30 de 38 (`V`) |
| Depende de | `0005` (`game.account`, `game.account_wallet`) e `0026` (`SELECT`/`UPDATE` da carteira para o admin) |
| É dependência de | `POST /accounts` do `wyd-admin` |
| Tabelas criadas | 0 |
| Objetos criados | 0 — só `GRANT` |

O `down` do arquivo ainda diz "Reversão de 0036" (`V`, linha 15): resto da numeração anterior. Vale o número `0030`.

## 2. O que o `up` concede

```sql
GRANT SELECT, INSERT ON game.account TO wyd_admin;
GRANT INSERT ON game.account_wallet TO wyd_admin;
```

O provisionamento de conta de jogo é do `wyd-admin` (`RF-POR-004`, `ADR-POR-0002`): ele grava a conta e a carteira com saldo zero na mesma transação. O portal não escreve em `game`; ele chama `POST /accounts`.

- `INSERT` na carteira **acrescenta** ao que `0026` já deu (`SELECT`, `UPDATE`).
- Não há `UPDATE` nem `DELETE` em `game.account` para o admin.
- `wyd_portal` continua sem `USAGE` em `game` desde `0001`.

## 3. O `down`

O `down` revoga só o que este arquivo concedeu: o `INSERT` da carteira e o `SELECT`/`INSERT` da conta. O `SELECT`/`UPDATE` da carteira, vindo de `0026`, permanece.

## 4. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SET ROLE wyd_admin; INSERT INTO game.account (...) VALUES (...);` → `INSERT 0 1`.
2. `SET ROLE wyd_admin; INSERT INTO game.account_wallet (account_id, coin) VALUES (..., 0);` → `INSERT 0 1`.
3. `SET ROLE wyd_admin; DELETE FROM game.account WHERE false;` → `42501`.
4. `SET ROLE wyd_portal; SELECT * FROM game.account;` → `42501` (sem `USAGE` em `game`).
5. Aplicar o `down` e repetir 1 → `42501`; repetir 2 → continua funcionando? Não: o `INSERT` foi revogado.

## 5. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Criação do papel e da conexão | provisionamento (`db/roles.sql`) |
| Contrato de `POST /accounts` | `wyd-admin` |
| Crédito e débito da carteira | `WYDDB-020`; aqui só nasce o saldo zero |
| Escrita de conta do portal | `0036_portal_gateway.sql` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
