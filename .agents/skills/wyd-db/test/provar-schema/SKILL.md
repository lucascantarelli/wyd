---
name: provar-schema
description: Prova que um arquivo da série do wyd-db faz o que a página diz, nas quatro camadas — estrutural, contrato, banco real e ciclo up/down/up — no PostgreSQL 17 local já atualizado (Compose `db`). Use antes de fechar issue de migration, ao reproduzir falha de CI com Postgres 17, e quando for preciso saber se a série inteira sobe do zero.
---

# Provar schema

## Quando usar

- Migration nova ou corrigida vai para merge.
- O CI falhou e é preciso reproduzir local com PostgreSQL 17.

Não use para testar comportamento de runtime (`game`/`portal`): ali a prova é de aplicação. Quando a
prova precisa de personagem, clã ou conteúdo já semeado, a seção "Dados de teste" prepara o dado por
factory — a prova mede o schema, não a existência da linha.

## Pré-requisitos

- PostgreSQL 17 local já no ar (`docker compose up -d --wait db`) e `.env` com os DSNs locais. Carregue
  as variáveis no shell sem imprimir valores (`set -a; . ./.env 2>/dev/null; set +a`); nunca copie
  DSN/senha para comando, doc, log ou relatório.
- Papéis e série: o serviço `db-init` do Compose provisiona os papéis, aplica a série e carrega o seed
  de dev (`docker compose run --rm db-init`). Sem os papéis, o `up` do ciclo morre em
  `role "wyd_owner" does not exist`; rode o `db-init` antes em base que precise do ciclo.
- Série contígua em `crates/wyd-db/migrations/`.
- Destrutivo (`down/up`, `runner`): use uma base local separada no mesmo PostgreSQL (por exemplo
  `wyd_reversao`/`wyd_runner`), **nunca** o banco `wyd` de desenvolvimento; não suba container
  descartável para provar o fluxo local. `reversibilidade_pg` roda o ciclo numa transação com
  `ROLLBACK` na base local preparada, sem recriar base.

## Passos

1. **Camada estrutural** — série aplicada em ordem, sem `ERROR`, numa base local separada (não no
   `wyd` de desenvolvimento se o objetivo for recriar do zero):

   ```bash
   # defina no ambiente local uma base separada, por exemplo: WYD_DB_TEST_URL=.../wyd_reversao
   DB_LOCAL="${WYD_DB_TEST_URL:?defina WYD_DB_TEST_URL no ambiente local}"
   for f in crates/wyd-db/migrations/*.sql; do
     awk '{l=$0; sub(sprintf("%c",13),"",l)}
          l=="-- migrate:up"{u=1;d=1;next} l=="-- migrate:down"{d=0;next} d{print l}' "$f" |
       psql "$DB_LOCAL" -v ON_ERROR_STOP=1 -X -q || break
   done
   ```

   Sem `psql` no host, use o mesmo laço via `docker compose exec -T db psql -U "$POSTGRES_USER" -d <base>`
   (o container já tem `POSTGRES_USER` e os papéis criados pelo `db-init`); não use `-U postgres`
   (o papel local é o do Compose).

2. **Camada de contrato** — o que a página promete existe com o tipo prometido:
   `docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d wyd -c "\\d content.<tabela>"'` (ou
   `psql "$WYD_DB_TEST_URL" -c '\d content.<tabela>'`), contagem de índices e constraints com o nome do
   padrão.
3. **Camada de banco real** — os alvos de integração. O harness (`tests/comum/mod.rs`) usa `psql` do
   PATH quando `WYD_DB_TEST_URL` existe (caminho do CI e deste host) e `docker exec` quando a
   variável é `WYD_DB_TEST_CONTAINER`. Os DSNs vêm do `.env` exportados no ambiente, nunca literais:

   ```bash
   # base local preparada (use uma base separada para alvos destrutivos)
   cargo test --manifest-path crates/wyd-db/Cargo.toml --test sistema -- --test-threads=1

   # sem psql instalado: usa o container do serviço db
   WYD_DB_TEST_CONTAINER=$(docker compose ps -q db) \
   WYD_DB_TEST_USER="$POSTGRES_USER" WYD_DB_TEST_DB=wyd \
     cargo test --manifest-path crates/wyd-db/Cargo.toml --test sistema -- --test-threads=1
   ```

   Os três alvos não têm o mesmo caminho de conexão; na base local atualizada:

   | Alvo | Caminho aceito | Comando | Espera |
   |---|---|---|---|
   | `sistema_pg` | container ou URL | o do bloco acima | cenários verdes |
   | `reversibilidade_pg` | container ou URL | `WYD_DB_TEST_URL=<base local preparada> cargo test --manifest-path crates/wyd-db/Cargo.toml --test reversibilidade -- --test-threads=1` | `verde` (~45 s) |
   | `runner_pg` | **só URL** | `WYD_DB_TEST_URL=<DSN do papel wyd_migrator na base local preparada> cargo test --manifest-path crates/wyd-db/Cargo.toml --test runner -- --test-threads=1` | `verde` (~31 s) |

   O `runner_pg` fala `sqlx` e lê **apenas** `WYD_DB_TEST_URL`; ele não aceita
   `WYD_DB_TEST_CONTAINER`. Com só a variável de container, os casos falham em 0,01 s com
   "WYD_DB_TEST_URL não definida". Ele exige o banco preparado com o papel `wyd_migrator` com `LOGIN`
   (o `db-init` provisiona os papéis) e não aplica a série; `reversibilidade_pg` desfaz e reaplica a
   série dentro de uma transação com `ROLLBACK`, por isso roda na base local preparada com os papéis
   do bloco de pré-requisitos, sem criar nem esvaziar base. Não rode o `runner_pg` contra o `wyd`
   de desenvolvimento com dados.
4. **Camada de ciclo** — aplicar `down` e aplicar `up` de novo devolve o mesmo estado; se sobrar
   objeto, o `down` está incompleto.
5. **Registre a evidência** na página (§ prova de execução) e no comentário da issue: comando, saída
   relevante e data.

## Dados de teste

Use quando o teste de integração precisa de conta, personagem, clã ou linha de conteúdo, ou quando
um teste falha conforme a ordem. Não use para semear conteúdo de release: isso é seed da série, com
dado medido.

- **Factory existente** em `crates/wyd-db/tests/comum/`: conta/personagem nascem de função com nome
  de teste, não de `INSERT` com id fixo. Id vem da sequência ou de `RETURNING`.
- **Cada teste cria o que usa e limpa o que criou** — transação com rollback ou limpeza explícita no
  início, nunca ordem implícita entre testes.
- **Sem `sleep`.** Sincronize por estado observável (linha existe, revisão mudou), não por tempo.
- **Sem estado global mutável** entre testes: nada de singleton ou variável de ambiente alterada no
  meio.
- **Conteúdo mínimo**: só a linha que o caso exercita, com `content_source` quando exigir.
- **Prova**: `cargo test --manifest-path crates/wyd-db/Cargo.toml --test sistema -- --test-threads=1`
  e de novo com `--test-threads=4`; os dois modos têm de passar. Fixture que precisa de conteúdo não
  medido vira lacuna; não invente linha só para o teste passar.

Dono das fixtures: `planejamento-0.1.0/wyd-db/specs/dados-de-teste.md` e
`wyd-docs/docs/sistemas/wyd-db/guia-teste/`.

## Como verificar

| Alegação | Prova |
|---|---|
| série sobe do zero | laço do passo 1 sem `ERROR`; contagem de arquivo e tabela fica com `plano-migrations.md` §3 |
| ordem aceita pelo runner | `runner_pg` verde **por `WYD_DB_TEST_URL`**, sem `NotContiguous` |
| `down` reverte | `reversibilidade_pg` verde; `to_regclass('content.<tabela>')` nulo depois do `down` |
| nada quebrou no resto | `make doc-build` |

## Quando parar e perguntar

- A falha é de dado, não de DDL (constraint recusando valor real): pare e leve ao dono — schema não
  se ajusta ao dado sem decisão.
- A falha só reproduz no CI: registre a diferença de ambiente (imagem, papel, versão) antes de mexer.

## Armadilhas

- **Rodar `psql -f` do arquivo inteiro**: os dois blocos rodam juntos e o `down` desfaz o teste.
- **Rodar o alvo de integração sem `WYD_DB_TEST_URL` nem `WYD_DB_TEST_CONTAINER`**: o harness
  aborta com "defina WYD_DB_TEST_URL … ou WYD_DB_TEST_CONTAINER" — vale para `sistema_pg` e
  `reversibilidade_pg`, que usam o harness comum.
- **Tentar `runner_pg` pelo container**: esse alvo não lê `WYD_DB_TEST_CONTAINER`; ele para em
  "WYD_DB_TEST_URL não definida" e nenhum dos casos roda, sem aviso de ambiente incompleto.
- **Rodar `reversibilidade_pg` em banco sem os papéis**: o `up` morre em `role "wyd_owner" does not
 exist`; rode `docker compose run --rm db-init` antes do ciclo. O ciclo termina em `ROLLBACK`, então
  a base continua com o schema e os dados que já tinha.
- **Rodar o `down/up` avulso no `wyd` de desenvolvimento**: apaga schema, seed e personagens; use uma
  base local separada no mesmo PostgreSQL ou o banco de CI próprio do job.
- **Concluir pelo `up`**: sem o ciclo, `down` quebrado passa.
- **Usar `make doc-build` como prova de schema**: ele só prova o site (links e âncoras); a prova do banco é o ciclo e os alvos `cargo`.
