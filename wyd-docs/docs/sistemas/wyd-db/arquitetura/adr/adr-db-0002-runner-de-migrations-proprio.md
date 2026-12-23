> Pergunta: "como a série 0.1.0 é descoberta, validada e aplicada, e o que impede duas versões do binário de escreverem juntas?"
> Público: Desenvolvedor que mexe em `crates/wyd-db/src/migracao/`
> Dono: equipe do `wyd-db`

**Estado:** aceito.

# ADR-DB-0002 — Runner de migrations próprio, com ledger por versão

## Contexto

A série 0.1.0 tem 40 arquivos em `crates/wyd-db/migrations/` e aplica DDL nos quatro schemas
(`content`, `game`, `portal` e `ops`). O runner precisa de contrato próprio de descoberta,
validação, checksum, lock, rollback e registro por versão. A decisão mora em
`crates/wyd-db/src/migracao/`; a entrada por linha de comando é `wyd-db migrate up|down`.

## Decisão

A série tem **runner próprio**, com seis pontos congelados:

1. **Ledger por versão, em `public`.** `public.schema_migrations (version, slug, checksum,
   applied_at)` com `version` como chave e forma conferida por `prepare`, sem `IF NOT EXISTS` cego.
2. **Checksum do arquivo inteiro.** SHA-256 sobre cabeçalho, `up` e `down`, com EOL normalizado.
3. **Uma transação por arquivo.** Arquivo e linha de ledger commitam juntos, com `search_path`
   vazio; falha desfaz só aquele arquivo e o ledger diz onde parou.
4. **Advisory lock de sessão.** Chave constante `0x5759_4404`, conexão dedicada e espera limitada.
   O lock é de sessão, não de transação, porque a sessão atravessa uma transação por arquivo.
5. **Decisão pura, SQL só pela porta.** `plan(set, applied) -> Plan` compara disco e ledger sem I/O;
   o SQL do arquivo atravessa apenas `MigrationTxn` e nenhum outro ponto emite SQL de controle.
6. **Três comandos, nada automático na biblioteca.** `status` (±`--check`), `apply` (±`--dry-run`) e
   `down --to`, com taxonomia de saída fixa. A biblioteca não aplica migration no boot; quem chama
   é o binário (`wyd-db migrate up|down`) ou a operação (`db-init`).

O preflight de papel (`current_user = 'wyd_migrator'`) é decisão da `ADR-DB-0001` e não se repete
aqui.

## Consequências

- **Positivas:** drift de conteúdo vira erro nomeado antes de aplicar; dois processos serializam em
  vez de corromper; todo arquivo tem `down`, então o rollback é executável; o ledger descreve
  exatamente o que está no banco; o erro de aplicação carrega a versão.
- **Negativas:** todo arquivo aplicado é imutável — corrigir um `.sql` já aplicado é erro de
  checksum e exige arquivo novo; o `0001` precisa de um `down` que derruba os quatro schemas, então
  o teste de ciclo exige banco descartável; o ledger é contrato público e mudar sua forma é mudança
  de desenho.
- **Invariantes:** arquivo aplicado é imutável; a série não abre transação; SQL só por
  `MigrationTxn`; `down` é comando explícito; `search_path` vazio dentro da transação; a biblioteca
  não emite `DROP` de schema nem de banco — o reset é o `down` dos próprios arquivos.

## Como verificar

```bash
# O runner não é chamado no boot
grep -rnE 'migrate::apply|migrate up' crates/wyd-server crates/wyd-admin --include='*.rs'   # sem saída

# Série aplicada e ledger completo
docker compose run --rm db-init
docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -tAc \
 "select count(*) from public.schema_migrations"'   # = ls crates/wyd-db/migrations/*.sql | wc -l

# Contratos do crate
cargo test -p wyd-db
```

## Referências

- `ADR-DB-0001` — provisionamento de papel fora da série.
- `ADR-DB-0003` — migrations fora do boot.
- `crates/wyd-db/src/migracao/` e `crates/wyd-db/src/bin/wyd-db.rs`.

## Revisão

Revisar quando houver mais de uma série no mesmo banco (exige coluna de série no ledger e muda a
chave), entrar réplica de leitura com migrations (o lock é por cluster, não por nó), ou o runner
passar a ter outro gatilho de execução.
