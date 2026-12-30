#!/usr/bin/env bash
set -u
cd /home/lucas/repositorios/wyd
export CARGO_TARGET_DIR=/mnt/d/wyd-build2/target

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

echo "=== DB_SISTEMA_UNFILTERED ==="
cargo test -p wyd-db --test sistema --locked -- --test-threads=1
RC=$?; echo "DB_SISTEMA_RC=$RC"

echo "=== SERVER_PG_SISTEMA_UNFILTERED ==="
cargo test -p wyd-server --features pg --test sistema --locked -- --test-threads=1
RC=$?; echo "SERVER_PG_SISTEMA_RC=$RC"

echo "=== WORKSPACE ==="
cargo test --workspace --locked -- --test-threads=1
RC=$?; echo "WORKSPACE_RC=$RC"

echo "=== ALL_DONE ==="
