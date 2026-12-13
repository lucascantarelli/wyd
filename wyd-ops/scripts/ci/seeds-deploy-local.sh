#!/usr/bin/env bash
# Verifica o deploy real dos seeds no banco de desenvolvimento do compose.
#
# O que ele faz, na ordem:
#   1. recria o volume `wyd-pgdata` (`docker compose down -v`);
#   2. sobe o `db` e aplica migrations e seeds pelo `db-init`;
#   3. confere as contagens do contrato do `.env.example` e rejeita linha órfã;
#   4. sobe `wyd-admin` e `wyd-portal` e prova o login da conta administradora
#      definida no `.env` (`WYD_ADMIN_EMAIL` e `WYD_ADMIN_PASSWORD`).
#
# O volume é descartável: este script APAGA o banco de desenvolvimento local.
# Uso: wyd-ops/scripts/ci/seeds-deploy-local.sh   (de qualquer cwd)
set -euo pipefail

export MSYS_NO_PATHCONV=1

RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$RAIZ"

LOG_DIR="$(mktemp -d "${TMPDIR:-/tmp}/wyd-seed-deploy-XXXXXX")"
ADMIN_PID=""
PORTAL_PID=""
PORTA_PORTAL=13000
PORTA_ADMIN=17600

limpar() {
  if [ -n "$PORTAL_PID" ]; then kill "$PORTAL_PID" >/dev/null 2>&1 || true; fi
  if [ -n "$ADMIN_PID" ]; then kill "$ADMIN_PID" >/dev/null 2>&1 || true; fi
  rm -rf "$LOG_DIR"
}
trap limpar EXIT

falhar() {
  echo "seeds-deploy: $*" >&2
  if [ -s "$LOG_DIR/admin.log" ]; then
    echo "--- wyd-admin ---" >&2
    tail -40 "$LOG_DIR/admin.log" >&2
  fi
  if [ -s "$LOG_DIR/portal.log" ]; then
    echo "--- wyd-portal ---" >&2
    tail -40 "$LOG_DIR/portal.log" >&2
  fi
  exit 1
}

valor() {
  printf '%s' "$COMPOSE_CFG" | node -e '
    let entrada = "";
    process.stdin.on("data", (parte) => { entrada += parte; });
    process.stdin.on("end", () => {
      const cfg = JSON.parse(entrada);
      const [servico, chave] = process.argv[1].split(".");
      const bruto = servico === "" ? cfg[chave] : (cfg.services?.[servico]?.environment?.[chave]);
      process.stdout.write(typeof bruto === "string" ? bruto : (bruto === undefined ? "" : String(bruto)));
    });
  ' "$1"
}

for comando in docker cargo node npm curl; do
  command -v "$comando" >/dev/null 2>&1 || falhar "falta o comando $comando"
done

COMPOSE_CFG="$(docker compose config --format json)"
POSTGRES_USER="$(valor db.POSTGRES_USER)"
POSTGRES_PASSWORD="$(valor db.POSTGRES_PASSWORD)"
POSTGRES_DB="$(valor db.POSTGRES_DB)"
WYD_DB_PORT="$(valor db.WYD_DB_PORT)"
ADMIN_EMAIL="$(valor db-init.WYD_ADMIN_EMAIL)"
ADMIN_PASSWORD="$(valor db-init.WYD_ADMIN_PASSWORD)"

: "${POSTGRES_USER:?defina POSTGRES_USER no .env}"
: "${POSTGRES_PASSWORD:?defina POSTGRES_PASSWORD no .env}"
: "${POSTGRES_DB:?defina POSTGRES_DB no .env}"
: "${ADMIN_EMAIL:?defina WYD_ADMIN_EMAIL no .env}"
: "${ADMIN_PASSWORD:?defina WYD_ADMIN_PASSWORD no .env}"
WYD_DB_PORT="${WYD_DB_PORT:-5432}"

# A senha entra na DSN por URL; o valor nunca é impresso.
SENHA_URL="$(SENHA="$POSTGRES_PASSWORD" node -e 'process.stdout.write(encodeURIComponent(process.env.SENHA))')"
DB_URL_PORTAL="postgres://wyd_portal:${SENHA_URL}@127.0.0.1:${WYD_DB_PORT}/${POSTGRES_DB}"
DB_URL_ADMIN="postgres://wyd_admin:${SENHA_URL}@127.0.0.1:${WYD_DB_PORT}/${POSTGRES_DB}"

echo "seeds-deploy: recriando o volume e aplicando migrations e seeds"
docker compose build db-init >"$LOG_DIR/build-db.log" 2>&1 \
  || { tail -40 "$LOG_DIR/build-db.log" >&2; falhar "falhou o build do db-init"; }
docker compose down -v
docker compose up -d --wait db
docker compose run --rm db-init

echo "seeds-deploy: conferindo contagens e chaves"
docker compose exec -T db psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 -q <<'SQL'
DO $$
DECLARE
    n bigint;
BEGIN
    SELECT count(*) INTO n FROM portal.person;
    IF n <> 2 THEN RAISE EXCEPTION 'pessoas: esperado 2, obtido %', n; END IF;
    SELECT count(*) INTO n FROM game.account;
    IF n <> 6 THEN RAISE EXCEPTION 'contas: esperado 6, obtido %', n; END IF;
    SELECT count(*) INTO n FROM game.character;
    IF n <> 10 THEN RAISE EXCEPTION 'personagens: esperado 10, obtido %', n; END IF;
    SELECT count(*) INTO n FROM portal.market_listing;
    IF n <> 10 THEN RAISE EXCEPTION 'anúncios: esperado 10, obtido %', n; END IF;
    SELECT count(*) INTO n FROM game.market_escrow;
    IF n <> 10 THEN RAISE EXCEPTION 'custódias: esperado 10, obtido %', n; END IF;
    SELECT count(*) INTO n FROM portal.market_wallet;
    IF n <> 6 THEN RAISE EXCEPTION 'carteiras do mercado: esperado 6, obtido %', n; END IF;
    SELECT count(*) INTO n FROM game.account_wallet;
    IF n <> 5 THEN RAISE EXCEPTION 'carteiras de jogo: esperado 5, obtido %', n; END IF;
    SELECT count(*) INTO n FROM portal.market_fee_rule;
    IF n <> 2 THEN RAISE EXCEPTION 'taxas: esperado 2, obtido %', n; END IF;
    SELECT count(*) INTO n FROM portal.market_ledger;
    IF n <> 13 THEN RAISE EXCEPTION 'extrato: esperado 13, obtido %', n; END IF;
    SELECT count(*) INTO n FROM portal.market_bid;
    IF n <> 8 THEN RAISE EXCEPTION 'lances: esperado 8, obtido %', n; END IF;
    SELECT count(*) INTO n FROM portal.market_transaction;
    IF n <> 3 THEN RAISE EXCEPTION 'transações: esperado 3, obtido %', n; END IF;
    SELECT count(*) INTO n FROM portal.market_notification;
    IF n <> 6 THEN RAISE EXCEPTION 'notificações: esperado 6, obtido %', n; END IF;
    SELECT count(*) INTO n FROM portal.market_reputation;
    IF n <> 6 THEN RAISE EXCEPTION 'reputação: esperado 6, obtido %', n; END IF;

    IF EXISTS (
        SELECT 1 FROM portal.market_listing l
          LEFT JOIN game.character c ON c.id = l.character_id
         WHERE c.id IS NULL
    ) THEN RAISE EXCEPTION 'anúncio sem personagem'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_listing l
          LEFT JOIN game.account a ON a.id = l.seller_account_id
         WHERE a.id IS NULL
    ) THEN RAISE EXCEPTION 'anúncio sem vendedor'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_listing l
          LEFT JOIN game.market_escrow e ON e.id = l.escrow_ref
         WHERE e.id IS NULL OR e.listing_ref <> l.id
    ) THEN RAISE EXCEPTION 'anúncio sem custódia correspondente'; END IF;
    IF EXISTS (
        SELECT 1 FROM game.market_escrow e
          LEFT JOIN game.character c ON c.id = e.character_id
         WHERE c.id IS NULL
    ) THEN RAISE EXCEPTION 'custódia sem personagem'; END IF;
    IF EXISTS (
        SELECT 1 FROM game.market_escrow e
          LEFT JOIN portal.market_listing l ON l.id = e.listing_ref
         WHERE l.id IS NULL
    ) THEN RAISE EXCEPTION 'custódia sem anúncio'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_wallet w
          LEFT JOIN game.account a ON a.id = w.account_id
         WHERE a.id IS NULL
    ) THEN RAISE EXCEPTION 'carteira de mercado sem conta'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_ledger l
          LEFT JOIN game.account a ON a.id = l.account_id
         WHERE a.id IS NULL
    ) THEN RAISE EXCEPTION 'extrato sem conta'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_bid b
          LEFT JOIN game.account a ON a.id = b.bidder_account_id
         WHERE a.id IS NULL
    ) THEN RAISE EXCEPTION 'lance sem conta'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_transaction t
          LEFT JOIN game.account b ON b.id = t.buyer_account_id
          LEFT JOIN game.account s ON s.id = t.seller_account_id
         WHERE b.id IS NULL OR s.id IS NULL
    ) THEN RAISE EXCEPTION 'transação sem comprador ou vendedor'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_notification n
          LEFT JOIN game.account a ON a.id = n.account_id
         WHERE a.id IS NULL
    ) THEN RAISE EXCEPTION 'notificação sem conta'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_dispute d
          LEFT JOIN game.account a ON a.id = d.opened_by_account_id
         WHERE a.id IS NULL
    ) THEN RAISE EXCEPTION 'disputa sem conta'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_review r
          LEFT JOIN game.account a ON a.id = r.reviewer_account_id
          LEFT JOIN game.account s ON s.id = r.seller_account_id
         WHERE a.id IS NULL OR s.id IS NULL
    ) THEN RAISE EXCEPTION 'avaliação sem conta'; END IF;
    IF EXISTS (
        SELECT 1 FROM portal.market_reputation r
          LEFT JOIN game.account a ON a.id = r.account_id
         WHERE a.id IS NULL
    ) THEN RAISE EXCEPTION 'reputação sem conta'; END IF;
    IF EXISTS (
        SELECT 1 FROM game.account_wallet w
          LEFT JOIN game.account a ON a.id = w.account_id
         WHERE a.id IS NULL
    ) THEN RAISE EXCEPTION 'carteira de jogo sem conta'; END IF;
END $$;
SQL

ADMIN_PESSOA="$(docker compose exec -T db psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" \
  -v ON_ERROR_STOP=1 -v admin_email="$ADMIN_EMAIL" -At <<'SQL'
SELECT count(*) FROM portal.person
 WHERE email_fold = lower(:'admin_email') AND role = 'admin';
SQL
)"
[ "$ADMIN_PESSOA" = "1" ] || falhar "a pessoa $ADMIN_EMAIL não existe como admin"

echo "seeds-deploy: compilando binários para o login"
cargo build -q -p wyd-admin >"$LOG_DIR/build-admin.log" 2>&1 \
  || { tail -40 "$LOG_DIR/build-admin.log" >&2; falhar "falhou o build do wyd-admin"; }
npm --prefix wyd-portal run build >"$LOG_DIR/build-portal.log" 2>&1 \
  || { tail -40 "$LOG_DIR/build-portal.log" >&2; falhar "falhou o build do portal"; }

echo "seeds-deploy: subindo wyd-admin e portal"
(
  cd "$RAIZ"
  exec env \
    WYD_DB_URL_ADMIN="$DB_URL_ADMIN" \
    WYD_ADMIN_SERVICE_TOKEN=seed-check-token \
    WYD_GATEWAY_BIND="127.0.0.1:${PORTA_ADMIN}" \
    ./target/debug/wyd-admin
) >"$LOG_DIR/admin.log" 2>&1 &
ADMIN_PID=$!

(
  cd "$RAIZ/wyd-portal"
  exec env \
    DATABASE_URL="$DB_URL_PORTAL" \
    WYD_ADMIN_URL="http://127.0.0.1:${PORTA_ADMIN}" \
    WYD_ADMIN_TOKEN=seed-check-token \
    SESSION_SECRET="seed-check-secret-0123456789abcdef" \
    MFA_KEY="0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef" \
    node node_modules/next/dist/bin/next start -p "$PORTA_PORTAL" -H 127.0.0.1
) >"$LOG_DIR/portal.log" 2>&1 &
PORTAL_PID=$!

pronto=0
for _ in $(seq 1 60); do
  if curl -sf "http://127.0.0.1:${PORTA_ADMIN}/health" >/dev/null 2>&1 \
     && curl -sf "http://127.0.0.1:${PORTA_PORTAL}/api/health" >/dev/null 2>&1; then
    pronto=1
    break
  fi
  sleep 1
done
[ "$pronto" = "1" ] || falhar "portal ou admin não ficou pronto"

STATUS_LOGIN="$(ADMIN_EMAIL="$ADMIN_EMAIL" ADMIN_PASSWORD="$ADMIN_PASSWORD" node -e '
  process.stdout.write(JSON.stringify({ email: process.env.ADMIN_EMAIL, password: process.env.ADMIN_PASSWORD }));
' | curl -sS -o "$LOG_DIR/login.json" -w '%{http_code}' \
      -c "$LOG_DIR/cookie.txt" \
      -X POST "http://127.0.0.1:${PORTA_PORTAL}/api/auth/login" \
      -H 'content-type: application/json' --data-binary @-)"
[ "$STATUS_LOGIN" = "200" ] || falhar "login de $ADMIN_EMAIL devolveu HTTP $STATUS_LOGIN"
grep -q '"ok":true' "$LOG_DIR/login.json" || falhar "login de $ADMIN_EMAIL não devolveu ok"

STATUS_ADMIN="$(curl -sS -b "$LOG_DIR/cookie.txt" -o /dev/null -w '%{http_code}' \
  "http://127.0.0.1:${PORTA_PORTAL}/admin")"
[ "$STATUS_ADMIN" = "200" ] || falhar "página /admin devolveu HTTP $STATUS_ADMIN"

echo "seeds-deploy: OK — volume recriado, seeds aplicados, contagens coerentes e login de $ADMIN_EMAIL válido"
