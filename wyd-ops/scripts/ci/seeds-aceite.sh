#!/usr/bin/env bash
# Valida os seeds de desenvolvimento de ponta a ponta, sem passo manual.
#
# O que ele faz, na ordem:
#   1. sobe um PostgreSQL descartável — `initdb` local quando o host tem as ferramentas,
#      senão um container `postgres:17` (a mesma imagem do compose);
#   2. cria os papéis de `db-prepare.sh` e aplica a série como `wyd_migrator`;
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

# O seed do staff lê estes nomes do ambiente. Os hashes aqui são fixtures de aceite
# (m=8, sem senha real); o script não testa login. O `db-init` calcula hashes reais a
# partir de `WYD_ADMIN_PASSWORD` e das senhas das contas.
export WYD_ADMIN_EMAIL="${WYD_ADMIN_EMAIL:-admin1@wyd.local}"
export WYD_ADMIN_ACCOUNTS="${WYD_ADMIN_ACCOUNTS:-[\"admin1\",\"admin2\",\"admin3\",\"admin4\",\"admin5\"]}"
export WYD_ADMIN_PASSWORD_HASH="${WYD_ADMIN_PASSWORD_HASH:-\$argon2id\$v=19\$m=8,t=1,p=1\$c2FsdA==\$Zml4dHVyZQ}"
export WYD_ADMIN_ACCOUNTS_PASSWORD_HASH="${WYD_ADMIN_ACCOUNTS_PASSWORD_HASH:-\$argon2id\$v=19\$m=8,t=1,p=1\$c2FsdA==\$Zml4dHVyZQ}"
export WYD_ADMIN_ACCOUNTS_PIN_HASH="${WYD_ADMIN_ACCOUNTS_PIN_HASH:-\$argon2id\$v=19\$m=8,t=1,p=1\$c2FsdA==\$Zml4dHVyZQ}"

SEEDS_REFERENCIA=(conteudo dev staff)
SEEDS_AMBIENTE=(portal personagens mercado admin)
IMAGEM="postgres:17@sha256:97fb53376be3e4fb1a8a61421daa69dcc3bf2fa39bda3259f5245f9a455af1a9"

MODO=""
CONTAINER=""
DIR_LOCAL=""

limpar() {
  if [ "$MODO" = docker ] && [ -n "$CONTAINER" ]; then
    docker rm -f "$CONTAINER" >/dev/null 2>&1 || true
  fi
  if [ "$MODO" = local ] && [ -n "$DIR_LOCAL" ]; then
    pg_ctl -D "$DIR_LOCAL/data" stop -m immediate >/dev/null 2>&1 || true
    rm -rf "$DIR_LOCAL"
  fi
}
trap limpar EXIT

# A saída do psql é a prova; nada de `-q` aqui. Os avisos vão para stderr.
sql_stdin() {
  if [ "$MODO" = local ]; then
    psql -X -q -v ON_ERROR_STOP=1 --single-transaction
  else
    docker exec -i "$CONTAINER" \
      psql -U postgres -d wyd -X -q -v ON_ERROR_STOP=1 --single-transaction
  fi
}

sql_arquivo() {
  sql_stdin <"$1"
}

# Consulta sem cabeçalho nem rodapé: uma linha por resultado, campos separados por `|`.
consultar() {
  if [ "$MODO" = local ]; then
    psql -X -v ON_ERROR_STOP=1 -qAt
  else
    docker exec -i "$CONTAINER" psql -U postgres -d wyd -X -v ON_ERROR_STOP=1 -qAt
  fi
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

if command -v initdb >/dev/null 2>&1 && command -v psql >/dev/null 2>&1; then
  MODO=local
  DIR_LOCAL="$(mktemp -d "${TMPDIR:-/tmp}/wyd-seeds-XXXXXX")"
  mkdir -p "$DIR_LOCAL/sock"
  echo "seeds-aceite: subindo PostgreSQL local descartável em $DIR_LOCAL" >&2
  initdb -D "$DIR_LOCAL/data" -U postgres --auth=trust -E UTF8 >/dev/null
  # Só socket: sem porta TCP, sem risco de colidir com outro banco da máquina.
  pg_ctl -D "$DIR_LOCAL/data" -l "$DIR_LOCAL/pg.log" \
    -o "-k $DIR_LOCAL/sock -p 5432 -c listen_addresses=''" start >/dev/null
  export PGHOST="$DIR_LOCAL/sock" PGPORT=5432 PGUSER=postgres PGDATABASE=wyd
  createdb wyd

  echo "seeds-aceite: criando papéis e aplicando a série" >&2
  bash wyd-ops/scripts/ci/db-prepare.sh e2e
  PGUSER=wyd_migrator bash wyd-ops/scripts/ci/apply-series.sh "$RAIZ"
else
  command -v docker >/dev/null 2>&1 || {
    echo "seeds-aceite: precisa de initdb+psql ou de docker" >&2
    exit 2
  }
  MODO=docker
  CONTAINER="wyd-seeds-aceite-$$"
  echo "seeds-aceite: subindo container $CONTAINER" >&2
  docker run -d --rm --name "$CONTAINER" \
    -e POSTGRES_PASSWORD=test -e POSTGRES_DB=wyd "$IMAGEM" >/dev/null

  pronto=0
  for _ in $(seq 1 60); do
    if docker exec "$CONTAINER" pg_isready -U postgres -d wyd >/dev/null 2>&1; then
      pronto=1
      break
    fi
    sleep 1
  done
  if [ "$pronto" -ne 1 ]; then
    echo "seeds-aceite: o PostgreSQL não ficou pronto" >&2
    docker logs "$CONTAINER" >&2 || true
    exit 1
  fi

  echo "seeds-aceite: criando papéis e aplicando a série" >&2
  docker exec -i \
    -e PGHOST=127.0.0.1 -e PGUSER=postgres -e PGPASSWORD=test -e PGDATABASE=wyd \
    "$CONTAINER" bash -s e2e < wyd-ops/scripts/ci/db-prepare.sh
  docker exec "$CONTAINER" mkdir -p /tmp/wyd-root/crates/wyd-db
  docker cp wyd-ops/scripts/ci/apply-series.sh "$CONTAINER:/tmp/apply-series.sh"
  docker cp crates/wyd-db/migrations "$CONTAINER:/tmp/wyd-root/crates/wyd-db/migrations"
  docker exec \
    -e PGHOST=127.0.0.1 -e PGUSER=wyd_migrator -e PGPASSWORD=test -e PGDATABASE=wyd \
    "$CONTAINER" bash /tmp/apply-series.sh /tmp/wyd-root
fi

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

echo "seeds-aceite: OK (modo $MODO) — 7 consultas em 0 e contagens estáveis na segunda execução"
