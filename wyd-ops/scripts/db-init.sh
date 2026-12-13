#!/bin/sh
# Bootstrap idempotente do banco de desenvolvimento.
#
# 1. papéis de cluster e estado de `public` (provisionamento, fora da série);
# 2. senha DEV-ONLY dos papéis de runtime (o container do compose é descartável);
# 3. migrations pelo runner do `wyd-db`, como `wyd_migrator` (série contígua + ledger);
# 4. seed DEV-ONLY, só com `WYD_DB_SEED=1`: referência (conteúdo, canais e contas) e os
#    quatro seeds de ambiente (portal, personagens, mercado e admin).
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
    # O seed do staff lê e-mail, lista de contas e hashes do ambiente. A senha e o PIN
    # vêm do `.env` e só existem em claro dentro do processo: o hash é calculado aqui e
    # exportado para o `psql`. O seed versionado não guarda senha, PIN nem hash.
    : "${WYD_ADMIN_EMAIL:?defina WYD_ADMIN_EMAIL no .env do db-init}"
    : "${WYD_ADMIN_PASSWORD:?defina WYD_ADMIN_PASSWORD no .env do db-init}"
    : "${WYD_ADMIN_ACCOUNTS:?defina WYD_ADMIN_ACCOUNTS no .env do db-init}"
    : "${WYD_ADMIN_ACCOUNTS_PASSWORD:?defina WYD_ADMIN_ACCOUNTS_PASSWORD no .env do db-init}"
    : "${WYD_ADMIN_ACCOUNTS_PIN:?defina WYD_ADMIN_ACCOUNTS_PIN no .env do db-init}"
    WYD_ADMIN_PASSWORD_HASH=$(wyd-db hash-senha "$WYD_ADMIN_PASSWORD")
    WYD_ADMIN_ACCOUNTS_PASSWORD_HASH=$(wyd-db hash-senha "$WYD_ADMIN_ACCOUNTS_PASSWORD")
    WYD_ADMIN_ACCOUNTS_PIN_HASH=$(wyd-db hash-senha "$WYD_ADMIN_ACCOUNTS_PIN")
    export WYD_ADMIN_EMAIL WYD_ADMIN_ACCOUNTS
    export WYD_ADMIN_PASSWORD_HASH WYD_ADMIN_ACCOUNTS_PASSWORD_HASH WYD_ADMIN_ACCOUNTS_PIN_HASH
    # `conteudo.sql` é dado de referência e carrega a versão em `content.content_version`. Se a
    # linha existe, o bloco de referência já rodou e repetir só produziria `duplicate key`
    # (medido em 2026-12-13).
    if [ "$(psql "$WYD_DB_URL" -Atc "SELECT to_regclass('content.content_version') IS NOT NULL
        AND EXISTS (SELECT 1 FROM content.content_version)")" = "t" ]; then
        echo "db-init: seed de referência já presente, pulado"
    else
        # Referência do jogo primeiro (catálogo e mundo), depois canal e contas de teste: nesta
        # ordem as chaves naturais das seeds seguintes já existem. Cada arquivo roda numa
        # transação só: falha no meio desfaz o arquivo e o próximo `db-init` recomeça limpo.
        for arquivo in conteudo.sql dev.sql staff.sql; do
            psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q --single-transaction -f "/seeds/$arquivo"
        done
        echo "db-init: seed de referência aplicado"
    fi
    # Os quatro seeds de ambiente são idempotentes por chave natural e sempre convergem: rodam
    # também em volume que já tem a referência, e a segunda execução não insere linha.
    for arquivo in portal.sql personagens.sql mercado.sql admin.sql; do
        psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q --single-transaction -f "/seeds/$arquivo"
    done
    echo "db-init: migrations e seeds aplicados"
else
    echo "db-init: migrations aplicadas"
fi
