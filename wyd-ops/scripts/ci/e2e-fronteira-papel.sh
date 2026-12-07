#!/usr/bin/env bash
# E2E da fronteira de papel: portal real + `wyd-admin` real + PostgreSQL real.
#
# Prova `POST /api/conta/personagens` → 201, carteira com `coin` 0 e `INSERT` direto do
# `wyd_portal` em `game.account` recusado com SQLSTATE 42501.
#
# Dois modos:
#   1. container (padrão): monta o `db-test` descartável em `tmpfs` e aplica papéis e a série
#      **como `wyd_migrator`**, dono das tabelas que `0001` usa nos `ALTER DEFAULT PRIVILEGES`
#      (aplicada como superusuário, o `wyd_portal` fica sem `INSERT` em `portal`).
#   2. job (CI): quando `WYD_TEST_ADMIN_URL` já vem definida, usa o banco do job — já preparado
#      com papéis e série como `wyd_migrator` — e não sobe container. Exige `DATABASE_URL`
#      (papel `wyd_portal`), `WYD_ADMIN_DB_URL` (papel `wyd_admin`) e `SESSION_SECRET`.
#      No CI (`CI` ou `GITHUB_ACTIONS`), faltar qualquer DSN é erro: sem esta guarda o script
#      cairia no `db-test`, que o job não tem, e falharia longe da causa.
#
# Uso: make e2e-fronteira
# Pré-requisitos: `cargo` e `npm`; no modo container, Docker e `node` (porta livre).
# `E2E_BUILD=1` força `npm run build` mesmo com `.next/BUILD_ID` presente.
set -euo pipefail

# Git Bash converte `/tmp/...` em caminho Windows antes de chamar o `docker`.
export MSYS_NO_PATHCONV=1

RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$RAIZ"

# O modo é escolhido pela presença de `WYD_TEST_ADMIN_URL`; no CI isso não pode ser implícito.
# (O job `portal` não tem `db-test`: cair no modo container ali falharia longe da causa.)
if [ "${GITHUB_ACTIONS:-}" = "true" ] || [ "${CI:-}" = "true" ]; then
  FALTANDO=()
  for nome in DATABASE_URL WYD_ADMIN_DB_URL WYD_TEST_ADMIN_URL; do
    [ -n "${!nome:-}" ] || FALTANDO+=("$nome")
  done
  if [ "${#FALTANDO[@]}" -gt 0 ]; then
    echo "erro: no CI o E2E da fronteira usa o banco do job e exige as três DSNs; faltando: ${FALTANDO[*]}" >&2
    echo "       DATABASE_URL (wyd_portal), WYD_ADMIN_DB_URL (wyd_admin) e WYD_TEST_ADMIN_URL (superusuário)" >&2
    echo "       o modo \`db-test\` só roda fora do CI" >&2
    exit 2
  fi
fi

if [ -n "${WYD_TEST_ADMIN_URL:-}" ]; then
  : "${DATABASE_URL:?no modo job, DATABASE_URL precisa apontar para o papel wyd_portal}"
  : "${WYD_ADMIN_DB_URL:?no modo job, WYD_ADMIN_DB_URL precisa apontar para o papel wyd_admin}"
  : "${SESSION_SECRET:?no modo job, SESSION_SECRET precisa estar definida}"
else
  limpar() { docker compose --profile test rm -sf db-test >/dev/null 2>&1 || true; }
  trap limpar EXIT

  # Papéis (com os `LOGIN` do E2E) e série como `wyd_migrator`; o helper escolhe a porta.
  read -r _ PORTA_DB <<<"$(wyd-ops/scripts/ci/db-test-prepare.sh e2e wyd_migrator)"

  export DATABASE_URL="postgres://wyd_portal:test@127.0.0.1:${PORTA_DB}/wyd"
  export WYD_ADMIN_DB_URL="postgres://wyd_admin:test@127.0.0.1:${PORTA_DB}/wyd"
  export WYD_TEST_ADMIN_URL="postgres://postgres:test@127.0.0.1:${PORTA_DB}/wyd"
  export SESSION_SECRET="e2e-fronteira-2026-0123456789abcdef0123456789"
fi

cargo build -p wyd-admin --locked >/dev/null

if [ ! -f wyd-portal/.next/BUILD_ID ] || [ "${E2E_BUILD:-0}" = "1" ]; then
  ( cd wyd-portal && npm run build )
fi

node wyd-portal/tests/e2e/fronteira-papel.mjs
