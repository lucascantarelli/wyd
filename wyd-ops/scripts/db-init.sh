#!/bin/sh
# Bootstrap idempotente do banco de desenvolvimento.
#
# 1. papéis de cluster e estado de `public` (provisionamento, fora da série);
# 2. senha DEV-ONLY dos papéis de runtime (o container do compose é descartável);
# 3. migrations pelo runner do `wyd-db`, como `wyd_migrator` (série contígua + ledger);
# 4. seed DEV-ONLY (`game.server_channel` e a conta `teste01`).
#
# A série não roda como o superusuário: os `ALTER DEFAULT PRIVILEGES FOR ROLE
# wyd_migrator` de `0001` só valem quando é ele quem cria as tabelas. Como
# superusuário, `wyd_portal` fica sem `INSERT` em `portal` e o portal do `make env`
# morre em 42501 — é o mesmo arranjo do job `portal` do `ci.yml`, que aplica a série
# como `wyd_migrator`.
set -eu

: "${WYD_DB_URL:?defina WYD_DB_URL no serviço db-init}"

export WYD_PROVISION_DSN="$WYD_DB_URL"
wyd-db provision apply

# Senha dos papéis de runtime vem de `POSTGRES_PASSWORD`, a mesma variável que o
# `WYD_MIGRATE_DSN` usa para logar como `wyd_migrator`: uma fonte só, e nenhum literal
# neste arquivo. O `.env` de desenvolvimento usa `test`. Só vale aqui — a imagem é `:dev`
# e o banco é o container descartável do compose. A senha entra como parâmetro do `psql`,
# não concatenada no texto do comando.
: "${POSTGRES_PASSWORD:?defina POSTGRES_PASSWORD no ambiente do db-init}"
# O SQL vai por `stdin`, e não por `-c`: o `psql` só interpola `:'senha'` no texto lido do
# `stdin`. `:"papel"` escapa o nome como identificador, então nem senha nem papel viram
# texto de comando montado à mão.
for papel in wyd_migrator wyd_portal wyd_game wyd_admin; do
    psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q \
        -v papel="$papel" -v senha="$POSTGRES_PASSWORD" <<'SQL'
ALTER ROLE :"papel" LOGIN PASSWORD :'senha';
SQL
done
# `roles.sql` não dá `CREATE`/`CONNECT` no banco nem em `public` a ninguém: sem estes
# dois grants o runner morre em `42501: permission denied for database`. É o que o
# `db-prepare.sh` faz nos modos `migrator` e `e2e`.
psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q -c "DO \$\$
BEGIN
    EXECUTE format('GRANT CREATE, CONNECT ON DATABASE %I TO wyd_migrator', current_database());
END
\$\$"
psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q -c "GRANT CREATE, USAGE ON SCHEMA public TO wyd_migrator"

if [ -n "${WYD_MIGRATE_DSN:-}" ]; then
    WYD_MIGRATE_DSN="$WYD_MIGRATE_DSN" \
    WYD_MIGRATIONS_DIR=/migrations \
        wyd-db migrate up
else
    # Sem DSN próprio, a série roda com o superusuário do container; o runner exige
    # a autorização explícita para esse caso.
    WYD_MIGRATE_DSN="$WYD_DB_URL" \
    WYD_MIGRATIONS_DIR=/migrations \
    WYD_MIGRATE_ALLOW_SUPERUSER=1 \
        wyd-db migrate up
fi

psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q -f /seeds/dev.sql
echo "db-init: migrations e seed aplicados"
