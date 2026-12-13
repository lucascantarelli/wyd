#!/usr/bin/env bash
# Roda o alvo `sistema` do `wyd-admin` com a feature `pg` contra o banco do docker compose.
#
# É o caminho reproduzível do `cargo test -p wyd-admin --features pg`: sem este script o alvo
# reprova no primeiro `connect`, porque ele exige dois DSNs que nenhum serviço do compose publica
# (`WYD_ADMIN_TEST_URL` com superusuário e `WYD_DB_URL_ADMIN` no papel `wyd_admin`).
#
# O que ele faz, na ordem:
#   1. sobe o `db` do compose e espera o `healthcheck`;
#   2. aplica a série e o seed pelo `db-init` (provisionamento + migrations, como no `make db-up`);
#   3. cria os seis papéis do projeto e dá `LOGIN` com senha de dev ao `wyd_admin`
#      (`db-prepare.sh admin`);
#   4. exporta os dois DSNs em `127.0.0.1` e roda o alvo `sistema` com `--test-threads=1`.
#
# Nenhum valor de `.env` é impresso: o script só os usa para montar os DSNs.
#
# Uso: wyd-ops/scripts/ci/admin-pg-local.sh [argumentos extras do cargo test]
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$RAIZ"

if [ ! -f .env ]; then
  echo "admin-pg-local: falta o .env na raiz; copie de .env.example e preencha POSTGRES_*" >&2
  exit 2
fi

# Os valores vêm do `docker compose config`, não de um `. ./.env`: o arquivo de ambiente é dado
# de máquina, pode ter valor com vírgula e espaço sem aspas (o shell recusaria a linha), e nada
# aqui precisa imprimi-lo. O `config` resolve interpolação e defaults como o próprio compose.
valor() {
  printf '%s' "$COMPOSE_CFG" | node -e '
    let entrada = "";
    process.stdin.on("data", (parte) => { entrada += parte; });
    process.stdin.on("end", () => {
      const cfg = JSON.parse(entrada);
      const [servico, chave] = process.argv[1].split(".");
      const bruto = servico === "" ? cfg[chave] : (cfg.services?.[servico]?.environment?.[chave]);
      const texto = typeof bruto === "string" ? bruto : (bruto === undefined ? "" : String(bruto));
      process.stdout.write(texto);
    });
  ' "$1"
}

COMPOSE_CFG="$(docker compose config --format json)"
POSTGRES_USER="$(valor db.POSTGRES_USER)"
POSTGRES_PASSWORD="$(valor db.POSTGRES_PASSWORD)"
POSTGRES_DB="$(valor db.POSTGRES_DB)"
WYD_DB_PORT="$(valor db.WYD_DB_PORT)"

: "${POSTGRES_USER:?defina POSTGRES_USER no .env}"
: "${POSTGRES_PASSWORD:?defina POSTGRES_PASSWORD no .env}"
: "${POSTGRES_DB:?defina POSTGRES_DB no .env}"
PORTA="${WYD_DB_PORT:-5432}"

echo "admin-pg-local: subindo o db do compose" >&2
docker compose up -d --wait db >&2

echo "admin-pg-local: aplicando provisionamento, série e seed (db-init)" >&2
docker compose run --rm db-init >&2

echo "admin-pg-local: criando papéis e dando LOGIN ao wyd_admin" >&2
CONTAINER="$(docker compose ps -q db)"
[ -n "$CONTAINER" ] || {
  echo "admin-pg-local: o serviço db não está no ar" >&2
  exit 2
}
docker exec -i \
  -e PGHOST=127.0.0.1 -e PGUSER="$POSTGRES_USER" \
  -e PGPASSWORD="$POSTGRES_PASSWORD" -e PGDATABASE="$POSTGRES_DB" \
  "$CONTAINER" bash -s admin < wyd-ops/scripts/ci/db-prepare.sh >&2

# Superusuário monta as fixtures; `wyd_admin` é o papel de runtime que o preflight do binário exige.
export WYD_ADMIN_TEST_URL="postgres://${POSTGRES_USER}:${POSTGRES_PASSWORD}@127.0.0.1:${PORTA}/${POSTGRES_DB}"
export WYD_DB_URL_ADMIN="postgres://wyd_admin:test@127.0.0.1:${PORTA}/${POSTGRES_DB}"
# Tokens de fixture do processo real; não são defaults de produção.
export WYD_ADMIN_SERVICE_TOKEN="admin-token"
export WYD_ADMIN_SERVICE_TOKEN_MODERATOR="moderator-token"
export WYD_ADMIN_SERVICE_TOKEN_MEMBER="member-token"

echo "admin-pg-local: rodando o alvo sistema (feature pg)" >&2
exec cargo test -p wyd-admin --features pg --test sistema -- --test-threads=1 "$@"
