#!/bin/sh
# Bootstrap idempotente do banco de desenvolvimento.
#
# 1. papéis de cluster e estado de `public` (provisionamento, fora da série);
# 2. migrations pelo runner do `wyd-db` (série contígua + ledger);
# 3. seed DEV-ONLY (`game.server_channel` e a conta `teste01`).
set -eu

: "${WYD_DB_URL:?defina WYD_DB_URL no serviço db-init}"

export WYD_PROVISION_DSN="$WYD_DB_URL"
wyd-db provision apply

WYD_MIGRATE_DSN="$WYD_DB_URL" \
WYD_MIGRATIONS_DIR=/migrations \
WYD_MIGRATE_ALLOW_SUPERUSER=1 \
    wyd-db migrate up

psql "$WYD_DB_URL" -v ON_ERROR_STOP=1 -q -f /seeds/dev.sql
echo "db-init: migrations e seed aplicados"
