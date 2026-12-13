> Pergunta: "qual privilégio de leitura o `wyd-admin` precisa para servir o portal, e por que ele não ganha escrita em `portal`?"
> Público: desenvolvimento, segurança e QA do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0033_gateway_read_grants.sql`; `proposta-reorganizacao-em-camadas.md` do `wyd-portal` §6.1 (fatia `G1`); `ddl-confirmado.md` §5.32 e §5.37–§5.38
> Revisado em: 2026-12-13

**Estado:** aceito (2026-12-13). É o `0033` da série renumerada por `B3` (2026-12-12); a página
`0033_ops_idempotency.md` desta pasta pertence à numeração anterior e continua dona de
`ops.idempotency_record`. O arquivo é de **privilégio**, sem tabela e sem view.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0033` |
| Arquivo | `crates/wyd-db/migrations/0033_gateway_read_grants.sql` |
| Schema | `portal` + `content` (sem objeto criado) |
| Posição | 33 de 34 |
| Depende de | `0001` (schemas), `0024_portal_content` (`portal.news`, `portal.guide`, `portal.launcher_release`), `0031`/`0032` (views de leitura do portal) e `0013`–`0015` (catálogo) |
| É dependência de | nada na série |
| Tabelas criadas | 0 |
| Objetos criados | 0 — `GRANT`/`REVOKE` |

## 2. Por que o arquivo existe (`G1`)

A decisão `G1` do `wyd-portal` (2026-12-11, opção B) faz do `wyd-admin` o caminho único de leitura do
portal público. O `wyd_admin` já tinha `USAGE` em `game` e `ops` desde `0032`; faltavam os dois schemas de
leitura (`portal`, `content`) e o `SELECT` nos objetos que as rotas consultam.

O papel continua **sem** `INSERT`/`UPDATE`/`DELETE` em `portal`: escrita de CMS e de conta é do
`wyd_portal` e não muda aqui.

## 3. DDL

```sql
-- migrate:up
GRANT USAGE ON SCHEMA portal  TO wyd_admin;
GRANT USAGE ON SCHEMA content TO wyd_admin;

GRANT SELECT ON portal.news, portal.guide, portal.launcher_release TO wyd_admin;

GRANT SELECT ON portal.v_home_stats, portal.v_ranking,
    portal.v_character_armory, portal.v_character_equipment, portal.v_character_skill
    TO wyd_admin;

GRANT SELECT ON content.item_catalog, content.v_item_sheet, content.map_definition,
    content.teleport_route, content.skill_catalog, content.skill_lineage, content.item_effect
    TO wyd_admin;

-- migrate:down
REVOKE SELECT ON content.item_catalog, content.v_item_sheet, content.map_definition,
    content.teleport_route, content.skill_catalog, content.skill_lineage, content.item_effect
    FROM wyd_admin;
REVOKE SELECT ON portal.v_home_stats, portal.v_ranking,
    portal.v_character_armory, portal.v_character_equipment, portal.v_character_skill
    FROM wyd_admin;
REVOKE SELECT ON portal.news, portal.guide, portal.launcher_release FROM wyd_admin;
REVOKE USAGE ON SCHEMA content FROM wyd_admin;
REVOKE USAGE ON SCHEMA portal  FROM wyd_admin;
```

O `down` revoga só o que este arquivo concedeu; o `USAGE` de `game`/`ops` e os `GRANT` de `0032`
continuam.

## 4. O que este arquivo não faz

- **Não cria o papel.** `CREATE ROLE` é do provisionamento (`ADR-DB-0001`).
- **Não dá escrita em `portal`.** O `INSERT` de conta e de CMS continua sendo do `wyd_portal`.
- **Não substitui as views.** A leitura de `game` continua passando por `portal.v_*` (`0031`/`0032`),
  sem `USAGE` de `wyd_portal` em `game`.

## 5. Provas

| Invariante | Como é verificado |
|---|---|
| leitura do admin não escreve em `portal` | `INSERT` como `wyd_admin` em `portal.news` devolve `42501` |
| a série continua contígua e termina em `0034` | `crates/wyd-db/tests/contrato/contrato_migrations.rs` |
| reversão | `REVOKE` de todos os `GRANT` do `up`, na ordem inversa; `has_table_privilege` volta a `false` |
