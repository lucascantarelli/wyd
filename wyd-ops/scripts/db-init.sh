#!/bin/sh
# Bootstrap idempotente do banco de desenvolvimento.
#
# 1. papéis de cluster e estado de `public` (provisionamento, fora da série);
# 2. senha DEV-ONLY dos papéis de runtime (o container do compose é descartável);
# 3. migrations pelo runner do `wyd-db`, como `wyd_migrator` (série contígua + ledger);
# 4. seed DEV-ONLY, só com `WYD_DB_SEED=1`: referência (conteúdo) e os seis seeds de
#    desenvolvimento (dev, staff, portal, personagens, mercado e admin).
#
# O caminho padrão da imagem é a migração. O seed é dado de desenvolvimento e fica fora
# dele: quem precisa de conteúdo semeado pede por variável.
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

if [ "${WYD_DB_SEED:-0}" = "1" ]; then
    # Os seeds leem login, e-mail, listas de contas e hashes do ambiente. Senha e PIN
    # vêm do `.env` e só existem em claro dentro do processo: os hashes são calculados
    # aqui e exportados para o `psql`. Nenhum seed versionado guarda senha, PIN nem hash
    # de credencial.
    : "${WYD_SERVER_LOGIN_USER:?defina WYD_SERVER_LOGIN_USER no .env do db-init}"
    : "${WYD_SERVER_LOGIN_PASSWORD:?defina WYD_SERVER_LOGIN_PASSWORD no .env do db-init}"
    : "${WYD_SERVER_LOGIN_PIN:?defina WYD_SERVER_LOGIN_PIN no .env do db-init}"
    : "${WYD_ADMIN_EMAIL:?defina WYD_ADMIN_EMAIL no .env do db-init}"
    : "${WYD_ADMIN_PASSWORD:?defina WYD_ADMIN_PASSWORD no .env do db-init}"
    : "${WYD_ADMIN_ACCOUNTS:?defina WYD_ADMIN_ACCOUNTS no .env do db-init}"
    : "${WYD_ADMIN_ACCOUNTS_PASSWORD:?defina WYD_ADMIN_ACCOUNTS_PASSWORD no .env do db-init}"
    : "${WYD_ADMIN_ACCOUNTS_PIN:?defina WYD_ADMIN_ACCOUNTS_PIN no .env do db-init}"
    WYD_SERVER_LOGIN_PASSWORD_HASH=$(wyd-db hash-senha "$WYD_SERVER_LOGIN_PASSWORD")
    WYD_SERVER_LOGIN_PIN_HASH=$(wyd-db hash-senha "$WYD_SERVER_LOGIN_PIN")
    WYD_ADMIN_PASSWORD_HASH=$(wyd-db hash-senha "$WYD_ADMIN_PASSWORD")
    WYD_ADMIN_ACCOUNTS_PASSWORD_HASH=$(wyd-db hash-senha "$WYD_ADMIN_ACCOUNTS_PASSWORD")
    WYD_ADMIN_ACCOUNTS_PIN_HASH=$(wyd-db hash-senha "$WYD_ADMIN_ACCOUNTS_PIN")
    export WYD_SERVER_LOGIN_USER WYD_SERVER_LOGIN_PASSWORD_HASH WYD_SERVER_LOGIN_PIN_HASH
    export WYD_ADMIN_EMAIL WYD_ADMIN_ACCOUNTS
    export WYD_ADMIN_PASSWORD_HASH WYD_ADMIN_ACCOUNTS_PASSWORD_HASH WYD_ADMIN_ACCOUNTS_PIN_HASH
    # `conteudo.sql` é dado de referência e carrega a versão em `content.content_version`. Se a
    # linha existe, o bloco de referência já rodou e repetir só produziria `duplicate key`
    # (medido em 2026-12-13). A tabela de catálogo também conta como referência presente: um banco
    # parcial que perdeu só o marcador não pode receber o arquivo inteiro de novo.
    if [ "$(psql "$WYD_DB_URL" -Atc "SELECT to_regclass('content.content_version') IS NOT NULL
        AND (EXISTS (SELECT 1 FROM content.content_version)
             OR EXISTS (SELECT 1 FROM content.item_catalog))")" != "t" ]; then
        psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q --single-transaction -f "/seeds/conteudo.sql"
        echo "db-init: seed de referência aplicado"
    else
        echo "db-init: seed de referência já presente, pulado"
    fi
    # `dev.sql` e `staff.sql` não ficam atrás do marcador de conteúdo: se a pessoa ou a conta
    # foram apagadas de um banco parcial, elas precisam voltar antes das seeds de ambiente.
    # Todas as seeds abaixo usam chave natural ou `ON CONFLICT` e podem rodar de novo.
    for arquivo in dev.sql staff.sql portal.sql personagens.sql mercado.sql admin.sql; do
        psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q --single-transaction -f "/seeds/$arquivo"
    done
    echo "db-init: migrations e seeds aplicados"
else
    echo "db-init: migrations aplicadas"
fi
