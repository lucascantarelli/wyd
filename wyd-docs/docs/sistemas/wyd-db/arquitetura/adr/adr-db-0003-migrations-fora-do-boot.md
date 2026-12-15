# ADR-DB-0003 — Migrations fora do boot: runner próprio, aplicado por passo explícito

> Pergunta: "por que a `0.1.0` não aplica migrations no boot, e como isso se verifica?"
> Público: Arquitetura, `wyd-db`, `wyd-server`, `wyd-admin` e operação
> Dono: equipe do `wyd-db` (com aprovação de arquitetura)
> `crates/wyd-server/src`; `.github/workflows/ci.yml`; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`

**Estado:** aceito.

## Contexto

A `0.1.0` aplica a série por comando explícito, não no boot:

| Fato | Estado atual |
|---|---|
| Código do runner | `crates/wyd-db/src/migracao/` |
| Chamada no boot | `grep -rn 'wyd_db::migrate\|migrate::apply' crates/wyd-server crates/wyd-admin --include='*.rs'` → **sem saída** |
| Caminho explícito | `wyd-db migrate up\|down` em `crates/wyd-db/src/bin/wyd-db.rs`; chamado por `wyd-ops/scripts/db-init.sh` (`provision apply` e `migrate up`) |
| Papéis no CI | o job `pg` prepara os papéis e aplica a série como `wyd_migrator`; o schema nunca é aplicado no boot |
| Compose | job one-shot `db-init` (`restart: "no"`, `depends_on: db: service_healthy`), que roda `provision apply`, `migrate up` e o seed; **nenhum binário de jogo** aplica schema |

A série é, portanto, aplicada por comando explícito — não por boot implícito.

## Decisão

A `0.1.0` **adota a divergência do `ADR-0024`**: o schema é aplicado pelo runner de `crates/wyd-db/src/migracao/`,
em passo explícito, e **nenhum binário de jogo aplica migration ao subir**. `wyd-server` e `wyd-admin`
consomem um schema que já existe; ausência de schema é erro de operação, não gatilho de `apply`.

O passo explícito pode ser empacotado num **job one-shot do Compose** (`db-init`, imagem
`wyd-ops/wyd-db.Dockerfile`): ele continua sendo um passo explícito, chamado pela operação
(`docker compose run --rm db-init`), e não um efeito do boot de `wyd-server`/`wyd-admin`. O dono
reativou o job. A recusa que valia aqui era a do desenho "serviço de migration
sempre no `up` da stack", não a do one-shot chamado por comando.

## Consequências

- **Positivas:** um único escritor do schema (o runner), com ledger e lock próprios; dois processos subindo
  juntos não competem por DDL; o deploy de código fica separado da mudança de schema, e o teste do runner
  (`runner_pg`, `reversibilidade_pg`) prova o caminho real em vez de um boot de produção.
- **Negativas/custos:** subir ambiente limpo passa a exigir um passo a mais (documentado na operação); e a
  sonda de prontidão precisa recusar schema ausente, senão `/ready` fica verde sobre banco vazio. O contrato
  de `/ready` **não** afirma isso em documento novo (`H`): a lacuna que o fecharia ainda não existe no
  `wyd-server`, e abri-la é passo separado, não parte deste ADR.
- **O que muda nos outros sistemas:** `wyd-server` e `wyd-admin` não ganham dependência do runner; a operação
  (`wyd-ops`) é quem chama `provision apply` e `migrate up`. O CLI do runner expõe `up` e `down` — **não**
  expõe `status` (`crates/wyd-db/src/bin/wyd-db.rs` recusa o comando). Nenhum contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Manter o `ADR-0024`: aplicar no boot dos dois binários | repete o defeito de dois escritores; esconde falha de schema dentro do start; impede `status`/`down --to` sem subir o jogo |
| Aplicar no boot de **um** binário (só `wyd-server`) | resolve a corrida, mas mantém deploy e schema acoplados e o papel de migração no processo de jogo |
| Job one-shot no Compose | **adotado, com ressalva**: o `db-init` roda `provision apply`, `migrate up` e o seed, com `restart: "no"` e `depends_on: db: service_healthy`, e é acionado por `docker compose run --rm db-init`. O custo aceito é o container `exited (0)` que o `docker compose up` deixa no `ps`; o ganho é o ambiente limpo ficar pronto com um comando, sem `psql` nem `cargo` no host. Não é caminho de produção: lá vale o passo explícito `wyd-db migrate up`. |
| Manter como está e não registrar | é o estado atual: a troca existe sem decisão, e o `ADR-0024` fica como decisão vigente de referência sem resposta na `0.1.0` |

## Como verificar

```bash
# 1. nenhum binário de jogo aplica migration ao subir (prova negativa)
grep -rn 'wyd_db::migrate\|migrate::apply' crates/wyd-server crates/wyd-admin --include='*.rs'   # sem saída

# 2. o caminho explícito existe e é o único (prova positiva)
git ls-files crates/wyd-db/src/migracao
grep -n 'wyd-db migrate up' wyd-ops/scripts/db-init.sh                                           # 1
grep -n 'migrate::Command::Apply' crates/wyd-db/src/bin/wyd-db.rs                                # 1
cargo test -p wyd-db --test contrato --locked

# 3. o CI prepara papéis, não schema
grep -n 'db-init' .github/workflows/ci.yml

# 4. o job one-shot do Compose aplica a série e o ledger bate com os arquivos
docker compose run --rm db-init                                                                  # exit 0
docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -tAc \
  "select count(*) from public.schema_migrations"'                                               # = ls crates/wyd-db/migrations/*.sql | wc -l
```

O item 1 vazio sozinho não prova nada — um binário poderia chamar o runner por outro caminho. A prova é o
item 1 vazio **mais** o item 2, que mostra que o único caminho de `apply` é o CLI chamado pela operação.
Reverter a decisão significa o item 1 ganhar saída ou o item 2 deixar de apontar `migrate up`.

## Referências

- `ADR-DB-0002` — runner próprio, ledger e lock.
- `crates/wyd-db/src/migracao/` e `wyd-ops/scripts/db-init.sh`.
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
