#!/usr/bin/env bash
# Valida os seeds de desenvolvimento de ponta a ponta, sem passo manual.
#
# O que ele faz, na ordem:
#   1. sobe um PostgreSQL descartável com `initdb` e `pg_ctl` (socket local, sem TCP);
#   2. cria os papéis da série e aplica as migrations como `wyd_migrator`;
#   3. aplica os sete seeds: referência (`conteudo`, `dev`, `staff`) e ambiente
#      (`portal`, `personagens`, `mercado`, `admin`);
#   4. roda os quatro seeds de ambiente outra vez e confere que nenhuma tabela de
#      `content`, `game`, `portal` ou `ops` ganhou linha;
#   5. roda as consultas de aceite da §7 de `plano-seeds-dev.md` e exige zero em todas.
#
# `conteudo.sql` roda uma vez só: ele não é idempotente e o `db-init` o pula quando
# `content.content_version` já tem linha. Os quatro seeds de ambiente são os que precisam
# sobreviver à segunda execução.
#
# O banco é descartável: o script não toca no `db` do compose nem em banco de dev.
#
# Uso: wyd-ops/scripts/ci/seeds-aceite.sh   (de qualquer cwd)
set -euo pipefail

# Git Bash converte `/tmp/...` em caminho Windows antes de chamar o `docker`.
export MSYS_NO_PATHCONV=1

RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$RAIZ"

for programa in initdb pg_ctl createdb psql awk; do
  if ! command -v "$programa" >/dev/null 2>&1; then
    echo "seeds-aceite: precisa de $programa no PATH" >&2
    exit 2
  fi
done

# O seed do staff e o de dev leem estes nomes do ambiente. Os hashes aqui são fixtures
# de aceite (m=8, sem senha real); o script não testa login. O `db-init` calcula hashes
# reais a partir de `WYD_ADMIN_PASSWORD`, `WYD_SERVER_LOGIN_PASSWORD` e dos PINs.
# shellcheck disable=SC2016 # os `$` fazem parte do hash argon2id literal
HASH_FIXTURE='$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ'
export WYD_SERVER_LOGIN_USER="${WYD_SERVER_LOGIN_USER:-teste01}"
export WYD_SERVER_LOGIN_PASSWORD_HASH="${WYD_SERVER_LOGIN_PASSWORD_HASH:-$HASH_FIXTURE}"
export WYD_SERVER_LOGIN_PIN_HASH="${WYD_SERVER_LOGIN_PIN_HASH:-$HASH_FIXTURE}"
export WYD_ADMIN_EMAIL="${WYD_ADMIN_EMAIL:-staff@test.invalid}"
export WYD_ADMIN_ACCOUNTS="${WYD_ADMIN_ACCOUNTS:-[\"admin1\",\"admin2\",\"admin3\",\"admin4\",\"admin5\"]}"
export WYD_ADMIN_PASSWORD_HASH="${WYD_ADMIN_PASSWORD_HASH:-$HASH_FIXTURE}"
export WYD_ADMIN_ACCOUNTS_PASSWORD_HASH="${WYD_ADMIN_ACCOUNTS_PASSWORD_HASH:-$HASH_FIXTURE}"
export WYD_ADMIN_ACCOUNTS_PIN_HASH="${WYD_ADMIN_ACCOUNTS_PIN_HASH:-$HASH_FIXTURE}"

SEEDS_REFERENCIA=(conteudo dev staff)
SEEDS_AMBIENTE=(portal personagens mercado admin)

DIR_LOCAL=""

limpar() {
  if [ -n "$DIR_LOCAL" ]; then
    pg_ctl -D "$DIR_LOCAL/data" stop -m immediate >/dev/null 2>&1 || true
    rm -rf "$DIR_LOCAL"
  fi
}
trap limpar EXIT

sql_stdin() {
  psql -X -q -v ON_ERROR_STOP=1 --single-transaction
}

sql_arquivo() {
  sql_stdin <"$1"
}

# Consulta sem cabeçalho nem rodapé: uma linha por resultado, campos separados por `|`.
consultar() {
  psql -X -v ON_ERROR_STOP=1 -qAt
}

# Reproduz o estado de ambiente de `db/roles.sql` (papéis e `public`) do contrato
# `provisionamento`, sem precisar compilar o `wyd-db`.
preparar_papeis() {
  psql -X -q -v ON_ERROR_STOP=1 --single-transaction <<'SQL'
DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_owner') THEN
    CREATE ROLE wyd_owner NOLOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_migrator') THEN
    CREATE ROLE wyd_migrator LOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_game') THEN
    CREATE ROLE wyd_game LOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_portal') THEN
    CREATE ROLE wyd_portal LOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_admin') THEN
    CREATE ROLE wyd_admin LOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_read') THEN
    CREATE ROLE wyd_read LOGIN;
  END IF;
END $$;
GRANT wyd_owner TO wyd_migrator;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT USAGE, CREATE ON SCHEMA public TO wyd_migrator;
GRANT CREATE, CONNECT ON DATABASE wyd TO wyd_migrator;
SQL
}

# Aplica o bloco `-- migrate:up` de cada migration, em ordem de nome, como o runner
# faz por arquivo. A separação textual evita depender do binário `wyd-db` compilado.
aplicar_serie() {
  local arquivo
  for arquivo in "$RAIZ"/crates/wyd-db/migrations/*.sql; do
    awk '
      { linha = $0; sub(sprintf("%c", 13), "", linha) }
      linha == "-- migrate:up"   { if (up) exit 4; up = 1; dentro = 1; next }
      linha == "-- migrate:down" { if (!up || down) exit 5; down = 1; dentro = 0; next }
      dentro { print linha }
      END { if (!up || !down) exit 6 }
    ' "$arquivo" |
      PGUSER=wyd_migrator psql -X -q -v ON_ERROR_STOP=1 --single-transaction
  done
}

# Snapshot de linhas por tabela nos quatro schemas do jogo. A tabela de destino é
# descartável, como o banco: só existe para comparar antes e depois da segunda execução.
snapshot() {
  sql_stdin <<SQL
set client_min_messages = warning;
drop table if exists public.$1;
create table public.$1 (tabela text primary key, linhas bigint);
do \$\$ declare r record; begin
  for r in select schemaname, tablename from pg_tables
            where schemaname in ('content', 'game', 'portal', 'ops') loop
    execute format(
      'insert into public.%I values (%L, (select count(*) from %I.%I))',
      '$1', r.schemaname || '.' || r.tablename, r.schemaname, r.tablename);
  end loop;
end \$\$;
SQL
}

DIR_LOCAL="$(mktemp -d "${TMPDIR:-/tmp}/wyd-seeds-XXXXXX")"
mkdir -p "$DIR_LOCAL/sock"
echo "seeds-aceite: subindo PostgreSQL local descartável em $DIR_LOCAL" >&2
initdb -D "$DIR_LOCAL/data" -U postgres --auth=trust -E UTF8 >/dev/null
# Só socket: sem porta TCP, sem risco de colidir com outro banco da máquina.
pg_ctl -D "$DIR_LOCAL/data" -l "$DIR_LOCAL/pg.log" \
  -o "-k $DIR_LOCAL/sock -p 5432 -c listen_addresses=''" start >/dev/null
export PGHOST="$DIR_LOCAL/sock" PGPORT=5432 PGUSER=postgres
createdb wyd
export PGDATABASE=wyd

echo "seeds-aceite: criando papéis e aplicando a série" >&2
preparar_papeis
aplicar_serie

echo "seeds-aceite: aplicando os sete seeds" >&2
for arquivo in "${SEEDS_REFERENCIA[@]}" "${SEEDS_AMBIENTE[@]}"; do
  sql_arquivo "crates/wyd-db/seeds/$arquivo.sql"
done

snapshot aceite_antes

echo "seeds-aceite: rodando os quatro seeds de ambiente outra vez" >&2
for arquivo in "${SEEDS_AMBIENTE[@]}"; do
  sql_arquivo "crates/wyd-db/seeds/$arquivo.sql"
done

snapshot aceite_depois

diferencas="$(consultar <<'SQL'
select coalesce(a.tabela, d.tabela) || ': antes=' || coalesce(a.linhas, -1)::text
       || ' depois=' || coalesce(d.linhas, -1)::text
  from public.aceite_antes a
  full join public.aceite_depois d using (tabela)
 where coalesce(a.linhas, -1) <> coalesce(d.linhas, -1)
 order by 1;
SQL
)"
if [ -n "$diferencas" ]; then
  echo "seeds-aceite: a segunda execução mudou a contagem das tabelas:" >&2
  printf '%s\n' "$diferencas" >&2
  exit 1
fi

resultado="$(consultar <<'SQL'
select 'q1_news_sem_autor',
       (select count(*) from portal.news where author_person_id is null)
union all
select 'q2_banner_personagem_inexistente',
       (select count(*) from portal.banner b
         where b.featured_character_id is not null
           and not exists (select 1 from game.character c where c.id = b.featured_character_id))
union all
select 'q3_listing_ativo_sem_custodia',
       (select count(*) from portal.market_listing where status = 'ativo' and escrow_ref is null)
union all
select 'q4_transacao_taxa',
       (select count(*) from portal.market_transaction
         where fee_amount + net_amount <> price_gross)
union all
select 'q5_item_fora_catalogo',
       (select count(*) from game.character_item i
         where not exists (select 1 from content.item_catalog c where c.item_index = i.item_index))
union all
select 'q6_carteira_vs_ledger',
       (select count(*) from (
          select a.id
            from game.account a
            join portal.market_wallet w on w.account_id = a.id
           where w.balance <> (select coalesce(sum(l.amount), 0)
                                 from portal.market_ledger l
                                where l.account_id = a.id)) s)
union all
select 'q7_content_version',
       (select count(*) from game.character
         where content_version <> (select max(id) from content.content_version))
order by 1;
SQL
)"

readarray -t linhas <<<"$resultado"
falhas=0
if [ "${#linhas[@]}" -ne 7 ]; then
  echo "seeds-aceite: esperava 7 consultas, recebi ${#linhas[@]}" >&2
  falhas=1
fi
for linha in "${linhas[@]}"; do
  valor="${linha##*|}"
  if [ "$valor" != "0" ]; then
    echo "seeds-aceite: ${linha%%|*} devolveu $valor (esperado 0)" >&2
    falhas=1
  fi
done
if [ "$falhas" -ne 0 ]; then
  exit 1
fi

echo "seeds-aceite: OK (modo local) — 7 consultas em 0 e contagens estáveis na segunda execução"
