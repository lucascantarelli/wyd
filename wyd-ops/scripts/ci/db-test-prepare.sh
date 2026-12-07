#!/usr/bin/env bash
# Sobe o `db-test` descartável do zero, cria os papéis e aplica a série.
#
# Imprime `<container> <porta>` na saída padrão; o restante vai para stderr. Quem chama decide
# quando removê-lo — `db-schema-local.sh` e o E2E da fronteira fazem isso no `trap`. Requer
# `node` só quando `WYD_DB_TEST_PORT` não vem definida (escolhe uma porta livre).
#
# Uso: db-test-prepare.sh <modo-papeis> <usuario-da-serie>
#   db-schema-local.sh   → db-test-prepare.sh nologin postgres
#   make e2e-fronteira (modo container) → db-test-prepare.sh e2e wyd_migrator
#
# A série roda como `$2` de propósito: os `ALTER DEFAULT PRIVILEGES` de `0001` são
# `FOR ROLE wyd_migrator`, então o E2E precisa das tabelas criadas por ele.
set -euo pipefail

# Git Bash converte `/tmp/...` em caminho Windows antes de chamar o `docker`.
export MSYS_NO_PATHCONV=1

RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$RAIZ"

MODO="${1:?uso: db-test-prepare.sh <modo-papeis> <usuario-da-serie>}"
USUARIO="${2:?uso: db-test-prepare.sh <modo-papeis> <usuario-da-serie>}"
COMPOSE=(docker compose --profile test)

# Porta livre quando não informada: a 55432 pode estar ocupada por outro banco de prova.
if [ -z "${WYD_DB_TEST_PORT:-}" ]; then
  WYD_DB_TEST_PORT="$(node -e 'const net=require("node:net");const s=net.createServer();s.listen(0,"127.0.0.1",()=>{process.stdout.write(String(s.address().port));s.close()})')"
fi
export WYD_DB_TEST_PORT

# Banco vazio de verdade: o `tmpfs` morre com o container recriado.
"${COMPOSE[@]}" rm -sf db-test >/dev/null 2>&1 || true
"${COMPOSE[@]}" up -d --wait db-test >&2
CONTAINER="$(docker inspect -f '{{.Name}}' "$("${COMPOSE[@]}" ps -q db-test)" | sed 's#^/##')"
[ -n "$CONTAINER" ]

docker exec -i \
  -e PGHOST=127.0.0.1 -e PGUSER=postgres -e PGPASSWORD=test -e PGDATABASE=wyd \
  "$CONTAINER" bash -s "$MODO" < wyd-ops/scripts/ci/db-prepare.sh

# O host pode não ter `psql`: a série roda dentro do container, com as migrations em `/tmp`.
docker cp wyd-ops/scripts/ci/apply-series.sh "$CONTAINER:/tmp/apply-series.sh"
docker exec "$CONTAINER" mkdir -p /tmp/wyd-root/crates/wyd-db
docker cp crates/wyd-db/migrations "$CONTAINER:/tmp/wyd-root/crates/wyd-db/migrations"
docker exec \
  -e PGHOST=127.0.0.1 -e PGUSER="$USUARIO" -e PGPASSWORD=test -e PGDATABASE=wyd \
  "$CONTAINER" bash /tmp/apply-series.sh /tmp/wyd-root

printf '%s %s\n' "$CONTAINER" "$WYD_DB_TEST_PORT"
