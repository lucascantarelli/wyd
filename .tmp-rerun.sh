#!/usr/bin/env bash
set -u
cd /home/lucas/repositorios/wyd

DBUSER="$(docker compose exec -T db sh -c 'printf %s "$POSTGRES_USER"')"
DBPASS="$(docker compose exec -T db sh -c 'printf %s "$POSTGRES_PASSWORD"')"
DSN="postgres://${DBUSER}:${DBPASS}@127.0.0.1:5432/wyd_test"
CONTAINER="$(docker compose ps -q db)"

export WYD_DB_TEST_CONTAINER="$CONTAINER"
export WYD_DB_TEST_USER="$DBUSER"
export WYD_DB_TEST_DB=wyd_test
export WYD_DB_TEST_DSN="$DSN"
export WYD_DB_TEST_URL="$DSN"
export WYD_SERVER_TEST_URL="$DSN"
export WYD_ADMIN_TEST_URL="$DSN"
export DATABASE_URL="$DSN"

cargo fmt --all >/dev/null 2>&1; echo "FMT_RC=$?"

cargo test -p wyd-core --test unidade --locked
RC=$?; echo "CORE_UNIDADE_RC=$RC"

cargo test -p wyd-db --test sistema quests_eventos_e_arenas_do_campo_existem --locked -- --test-threads=1
RC=$?; echo "SEEDS_RC=$RC"

cargo test -p wyd-server --features pg --test sistema party_trade_pg --locked -- --test-threads=1
RC=$?; echo "PARTY_TRADE_RC=$RC"

echo "=== ALL_DONE ==="
