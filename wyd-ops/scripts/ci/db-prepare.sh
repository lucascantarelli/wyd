#!/usr/bin/env bash
# Papéis de `db/roles.sql` para os alvos de sistema do `wyd-db`.
#
# Uso: db-prepare.sh <nenhum|nologin|migrator|admin|e2e>
# Espera PGHOST, PGPORT, PGUSER, PGPASSWORD e PGDATABASE no ambiente.
# `nenhum` deixa o cluster sem papéis: o alvo `provision_pg` os cria sozinho.
# `e2e` é o `migrator` + `wyd_portal`/`wyd_admin` com LOGIN, para o E2E da fronteira de papel.
set -euo pipefail

MODO="${1:?uso: db-prepare.sh <nenhum|nologin|migrator|admin|e2e>}"
case "$MODO" in
  nenhum | nologin | migrator | admin | e2e) ;;
  *)
    echo "modo inválido: $MODO (esperado nenhum, nologin, migrator, admin ou e2e)" >&2
    exit 2
    ;;
esac

if [ "$MODO" = "nenhum" ]; then
  exit 0
fi

PSQL=(psql -v ON_ERROR_STOP=1 -X -q)

existe() {
  [ "$("${PSQL[@]}" -tAc "SELECT 1 FROM pg_roles WHERE rolname='$1'")" = "1" ]
}

criar() {
  if ! existe "$1"; then
    "${PSQL[@]}" -c "CREATE ROLE $1 NOLOGIN"
  fi
}

for papel in wyd_owner wyd_migrator wyd_game wyd_portal wyd_admin wyd_read; do
  criar "$papel"
done

"${PSQL[@]}" -c "GRANT wyd_owner TO wyd_migrator"
"${PSQL[@]}" -c "GRANT CREATE, CONNECT ON DATABASE $PGDATABASE TO wyd_migrator"

# LOGIN e senha `test` valem só neste banco descartável. Quem precisa de cada papel:
#   migrator — o preflight do runner recusa outro usuário; `e2e` inclui este
#   admin    — o preflight do `wyd-admin` exige `current_user = 'wyd_admin'`
#   e2e      — os dois papéis de runtime conectam de verdade (`wyd_portal` e `wyd_admin`)
if [ "$MODO" = "migrator" ] || [ "$MODO" = "e2e" ]; then
  "${PSQL[@]}" -c "ALTER ROLE wyd_migrator LOGIN PASSWORD 'test'"
  "${PSQL[@]}" -c "GRANT CREATE, USAGE ON SCHEMA public TO wyd_migrator"
fi

case "$MODO" in
  admin | e2e) "${PSQL[@]}" -c "ALTER ROLE wyd_admin LOGIN PASSWORD 'test'" ;;
esac

if [ "$MODO" = "e2e" ]; then
  "${PSQL[@]}" -c "ALTER ROLE wyd_portal LOGIN PASSWORD 'test'"
fi
