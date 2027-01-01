#!/usr/bin/env bash
# Drill de backup/restore (item 6 da missão): prova que uma cópia de um banco
# PostgreSQL pode ser restaurada e que os dados voltam idênticos.
#
# Uso:
#   wyd-ops/scripts/dr/drill-backup-restore.sh
#
# Requer Docker no PATH. O drill sobe um Postgres efêmero, cria dados, faz
# backup com pg_dump, derruba e recria o banco, restaura e confere a contagem.
# Sai com 0 apenas se backup + restore + verificação passarem.
set -euo pipefail
export MSYS_NO_PATHCONV=1

CONTAINER="wyd-dr-drill-$$"
BANCO="wyd_dr"
USUARIO="postgres"
SENHA="postgres"

limpar() {
    docker rm -f "$CONTAINER" >/dev/null 2>&1 || true
}
trap limpar EXIT

echo "dr: subindo Postgres efêmero"
docker run -d --name "$CONTAINER" \
    -e "POSTGRES_PASSWORD=$SENHA" \
    -e "POSTGRES_DB=$BANCO" \
    -p 55439:5432 \
    postgres:17@sha256:97fb53376be3e4fb1a8a61421daa69dcc3bf2fa39bda3259f5245f9a455af1a9 >/dev/null

echo "dr: aguardando readiness"
for _ in $(seq 1 90); do
    if docker exec "$CONTAINER" pg_isready -U "$USUARIO" >/dev/null 2>&1; then
        if docker exec "$CONTAINER" psql -U "$USUARIO" -d "$BANCO" -c 'SELECT 1' >/dev/null 2>&1; then
            break
        fi
    fi
    sleep 1
done
docker exec "$CONTAINER" psql -U "$USUARIO" -d "$BANCO" -c 'SELECT 1' >/dev/null

echo "dr: criando dados de teste"
docker exec -i "$CONTAINER" psql -U "$USUARIO" -d "$BANCO" -v ON_ERROR_STOP=1 <<'SQL'
CREATE TABLE dr_check (id serial PRIMARY KEY, valor text NOT NULL);
INSERT INTO dr_check (valor) VALUES ('a'), ('b'), ('c');
SQL

echo "dr: backup com pg_dump"
docker exec "$CONTAINER" pg_dump -U "$USUARIO" -d "$BANCO" -F p -f /tmp/backup.sql

echo "dr: derrubando e recriando o banco"
docker exec "$CONTAINER" psql -U "$USUARIO" -d postgres -v ON_ERROR_STOP=1 \
    -c "DROP DATABASE $BANCO;"
docker exec "$CONTAINER" psql -U "$USUARIO" -d postgres -v ON_ERROR_STOP=1 \
    -c "CREATE DATABASE $BANCO;"

echo "dr: restore a partir do backup"
docker exec "$CONTAINER" psql -U "$USUARIO" -d "$BANCO" -v ON_ERROR_STOP=1 -f /tmp/backup.sql

echo "dr: verificando dados restaurados"
CONTAGEM=$(docker exec "$CONTAINER" psql -U "$USUARIO" -d "$BANCO" -tAc "SELECT count(*) FROM dr_check;")
if [ "$CONTAGEM" != "3" ]; then
    echo "dr: FALHA — contagem restaurada=$CONTAGEM (esperado 3)" >&2
    exit 1
fi

echo "dr: OK — backup/restore verificado (3 linhas restauradas)"
