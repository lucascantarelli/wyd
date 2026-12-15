> Pergunta: "os cinco papéis de cluster nascem dentro da série versionada ou numa fase própria de provisionamento?"
> Público: Arquiteto de schema e desenvolvedor do `wyd-db`
> Dono: equipe do `wyd-db`

**Estado:** aceito.

# ADR-DB-0001 — Provisionamento de papel é fase própria, fora da série versionada

## Contexto

A série 0.1.0 usa quatro schemas — `content`, `game`, `portal` e `ops` — e cinco papéis de cluster:
`wyd_owner`, `wyd_migrator`, `wyd_game`, `wyd_portal` e `wyd_read`. O `0001_bootstrap` cria
schemas, `GRANT` e default privileges e pressupõe os papéis existentes.

`CREATE ROLE` escreve em `pg_authid`, vale para o cluster inteiro e não viaja em `pg_dump`. O ledger
de migrations é por banco. Colocar `CREATE ROLE` na série exigiria `CREATEROLE` em todo processo que
migra, inclusive no servidor de jogo.

## Decisão

O provisionamento de papéis é uma fase anterior e separada da série versionada, executada uma vez
por cluster com DSN administrativo próprio.

1. **Papel não entra na série.** Nenhum arquivo de `crates/wyd-db/migrations/` contém `CREATE ROLE`,
   `ALTER ROLE`, `DROP ROLE` ou `GRANT <papel> TO`. A série continua DDL de banco.
2. **Uma fonte para os papéis.** A lista mora em código no `wyd-db`; `db/roles.sql` é artefato
   gerado, não editado à mão.
   3. **Provisionamento idempotente.** `CREATE ROLE` condicional por papel e `GRANT <dono> TO <membro>`
   separado para a associação.
4. **DSN administrativo separado.** `WYD_PROVISION_DSN` (com `CREATEROLE` e posse do banco) é lido
   só pelo passo de provisionamento. A DSN de migrations é de `wyd_migrator`; as de runtime são
   `wyd_game` e `wyd_portal`. Nenhuma delas cria papel.
5. **CLI do `wyd-db`.** O provisionamento é subcomando de `wyd-db` — `provision render`,
   `provision plan`, `provision apply` e `provision check` — e `migrate` fica na mesma CLI. O
   `wyd-admin` não provisiona nem aplica migration.
6. **Preflight de papel no runner.** `migrate::run` valida antes de carregar a série que
   `current_user = 'wyd_migrator'` e devolve erro próprio quando o papel não confere. O opt-out
   `WYD_MIGRATE_ALLOW_SUPERUSER=1` é só de desenvolvimento e fica logado.
   7. **Boot não provisiona e não aplica migration.** O caminho é `wyd-db migrate up|down`.
8. **O estado de `public` é do provisionamento.** O script gerado revoga o `CREATE` de `PUBLIC` e
   concede `USAGE` e `CREATE` a `wyd_migrator`. O `0001` não toca em `public`; `down` até vazio
   também não.

## Consequências

- **Positivas:** privilégio de cluster existe só no passo de provisionamento; reexecutar é no-op;
  boot com papel ausente falha com mensagem acionável; drift de papel é diagnosticável sem acesso
  manual ao banco; o reset da série não perde o estado de `public`.
- **Negativas:** o ambiente ganha uma segunda DSN, usada só pela operação; provisionar vira passo
  obrigatório antes da primeira subida; `db/roles.sql` deixa de ser editável à mão; `provision apply`
  exige `CREATEROLE` e posse do banco, então não roda em container de app.
- **Invariantes:** a série não contém DDL de cluster; processo de jogo ou portal nunca conecta com
  DSN administrativo; `db/roles.sql` é gerado; todo caminho de migration passa pelo preflight de
  papel; o reset da série nunca toca papel nem `public`.

## Alternativas consideradas

| Alternativa | Por que foi descartada |
|---|---|
| **`CREATE ROLE` dentro do `0001`** | O ledger é por banco e o papel é por cluster; `CREATE ROLE` exige `CREATEROLE` em toda conexão que migra. |
| `db/roles.sql` escrito à mão e aplicado via `psql` | Texto livre, sem detecção de drift nem prova em CI. |
| Só `docker-entrypoint-initdb.d` | O entrypoint só roda com `PGDATA` vazio; volume existente com papel novo não recebe nada. |
| Binário ou crate próprio (`wyd-provision`) | `crates/wyd-db` já publica a CLI `wyd-db`, que conhece os papéis e o runner. |
| Provisionar em todo boot do gateway como superusuário | Superfície permanente: o gateway precisaria de `CREATEROLE` para um passo que muda uma vez por ambiente. |

## Como verificar

```bash
# Papel fora da série
grep -rnE 'CREATE ROLE|ALTER ROLE|DROP ROLE' crates/wyd-db/migrations/   # sem saída

# Provisionamento e série no caminho explícito
grep -nE 'provision apply|migrate up' wyd-ops/scripts/db-init.sh

# Papéis preparados e série aplicada
docker compose run --rm db-init
```

## Referências

- `ADR-DB-0002` — runner de migrations, ledger e lock.
  - `crates/wyd-db/src/provisionamento/` e `crates/wyd-db/src/migracao/`.
- `README.md` — tabela de variáveis de ambiente.

## Revisão

Revisar quando houver mais de um banco por cluster com séries diferentes, entrar réplica de leitura
  ou RLS, ou o provisionamento passar a gerenciar senha e rotação.
