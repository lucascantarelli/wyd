#!/usr/bin/env bash
# Integração do workspace: mede `kind(test)`, explica o que exige banco e roda.
#
# Regra de teste do projeto: falta de ambiente reprova, não pula. Isso vale para os alvos que
# exigem PostgreSQL 17 (`wyd-db` sistema/runner/reversibilidade/provision, `wyd-admin` e
# `wyd-server` sistema). Sem o DSN, eles reprovam de propósito — e o comando inteiro parece bug
# de código.
#
# Este script fecha a lacuna sem desligar nem filtrar teste: ele lista a suíte inteira (os mesmos
# testes contáveis), diz quantos exigem banco e como subir aqui, e só executa quando o ambiente
# existe. O código dos testes não muda.
set -uo pipefail

cd "$(dirname "$0")/../../.." || exit 1

lista=$(cargo nextest list --workspace --all-features -E 'kind(test)' 2>&1) || {
	printf '%s\n' "$lista" >&2
	exit 1
}

total=$(printf '%s\n' "$lista" | grep -cE '^[a-z0-9_-]+::')
banco=$(printf '%s\n' "$lista" | grep -cE '^(wyd-db::(sistema|runner|reversibilidade|provision)|wyd-admin::sistema|wyd-server::sistema) ')
sem_banco=$((total - banco))

if [ -n "${WYD_DB_TEST_URL:-}" ] && [ -n "${WYD_ADMIN_TEST_URL:-}" ]; then
	exec cargo nextest run --workspace --all-features --no-fail-fast -E 'kind(test)'
fi

cat <<EOF
integração do workspace: $total testes em \`kind(test)\`
  $sem_banco ficam fora dos alvos de banco
  $banco estão nos alvos que declaram PostgreSQL 17 com a série aplicada:
    - wyd-db: alvos sistema, runner, reversibilidade e provision (WYD_DB_TEST_URL)
    - wyd-admin: alvo sistema, feature pg (WYD_ADMIN_TEST_URL e WYD_DB_URL_ADMIN)
    - wyd-server: alvo sistema, feature pg (WYD_SERVER_TEST_URL)

Nada foi executado. Dos $banco testes desses alvos, os que abrem conexão reprovam sem as DSNs: reprovam de
propósito, não pulam — sem o ambiente, o vermelho parece bug de código, e é por isso que o alvo para
antes de rodar. Os demais testes desses alvos só conferem arquivo ou schema e passam sem banco.

Quantos reprovam depende do código de cada teste, não do nome do alvo, então este script não fixa
esse número: ele sai da execução. A última medição da divisão está em \`ajustes-devops.md\` §5.6, com
a data, e só ali.

Os $total continuam contáveis: a lista acima saiu de
\`cargo nextest list --workspace --all-features -E 'kind(test)'\`.

Como rodar aqui:
  1. suba o banco:    docker compose up -d db
  2. prepare a base:  bash wyd-ops/scripts/ci/db-schema-local.sh
  3. exporte os DSNs com os valores de .env.example e rode o alvo de novo.

Documento: ajustes-devops.md §5.6 e
planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md §5.
EOF
exit 2
