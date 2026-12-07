#!/usr/bin/env bash
# Prepara o PostgreSQL 17 local do zero e roda o alvo `sistema_pg`.
#
# Equivale à matriz `pg / schema` de `.github/workflows/ci.yml`: papéis `nologin` e a
# série `-- migrate:up`. A preparação do `db-test` (container `tmpfs` recriado, papéis de
# `db-prepare.sh` e série dentro do container, já que o host pode não ter `psql`) fica no
# `db-test-prepare.sh`, compartilhado com o E2E da fronteira.
#
# Uso: wyd-ops/scripts/ci/db-schema-local.sh   (de qualquer cwd)
set -euo pipefail

# Git Bash converte `/tmp/...` em caminho Windows antes de chamar o `docker`.
export MSYS_NO_PATHCONV=1

RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$RAIZ"

SERVICE="db-test"
COMPOSE=(docker compose --profile test)

# O banco de teste não sobrevive ao comando; o volume do `db` de dev não é tocado.
limpar() { "${COMPOSE[@]}" rm -sf "$SERVICE" >/dev/null 2>&1 || true; }
trap limpar EXIT

# Papéis `nologin`, série como `postgres` e porta livre quando `WYD_DB_TEST_PORT` não vem.
read -r CONTAINER PORTA_DB <<<"$(wyd-ops/scripts/ci/db-test-prepare.sh nologin postgres)"

# Alvo, com o container (psql) e a DSN (casos sqlx) apontando para o mesmo `db-test`.
WYD_DB_TEST_CONTAINER="$CONTAINER" \
WYD_DB_TEST_DSN="postgres://postgres:test@127.0.0.1:${PORTA_DB}/wyd" \
  cargo test --manifest-path crates/wyd-db/Cargo.toml --test sistema_pg -- --test-threads=1
