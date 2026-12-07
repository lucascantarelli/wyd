-- migrate:up
-- Provisionamento de conta de jogo pelo `wyd-admin` (`RF-POR-004`, `ADR-POR-0002`).
-- O portal não escreve em `game`: ele chama `POST /accounts` no admin, que grava a conta e a
-- carteira com saldo zero na própria transação. O `wyd_portal` continua sem `USAGE` em `game`
-- (`0001`), e o teste de fronteira de `ddl-confirmado.md` §"fronteira: portal não escreve em game"
-- segue valendo. `game.account_wallet` já tem `SELECT`/`UPDATE` em `0032`; aqui entra só o `INSERT`.
GRANT SELECT, INSERT ON game.account TO wyd_admin;
GRANT INSERT ON game.account_wallet TO wyd_admin;
-- migrate:down
-- Reversão de 0036: devolve só o que este arquivo concedeu; o `SELECT`/`UPDATE` da carteira veio
-- de `0032` e permanece.
REVOKE INSERT ON game.account_wallet FROM wyd_admin;
REVOKE SELECT, INSERT ON game.account FROM wyd_admin;
