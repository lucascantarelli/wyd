#!/usr/bin/env bash
set -u
cd /home/lucas/repositorios/wyd
docker compose exec -T db sh -c '
psql -U "$POSTGRES_USER" -d wyd_test -v ON_ERROR_STOP=1 <<SQL
BEGIN;
CREATE TABLE public.tmp_perm_probe(id int);
SET LOCAL ROLE wyd_game;
SELECT * FROM public.tmp_perm_probe;
ROLLBACK;
SQL
'
echo "PROBE_RC=$?"
