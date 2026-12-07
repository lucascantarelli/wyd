# WYDDB-035 — escrever 0001_bootstrap.sql

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 7 — migrations e evolução de schema


## Contexto

`0001` cria os quatro schemas, a função de `updated_at` e `content_version`; sem ele, nenhum outro arquivo da série aplica.

## Entregável

Escrever `0001_bootstrap.sql` com `up`/`down`, schemas `content`, `game`, `portal`, `ops`, função e `content_version`, conforme `ddl-confirmado.md` §3.

## DoD

- [x] `up` cria os quatro schemas, a função e a versão; `down` remove tudo que criou.
- [x] Nenhum `ALTER TABLE`, seed de conteúdo ou FK para arquivo futuro.
- [x] O contrato estrutural passa e o ciclo `up → down → up` é idempotente.
- [x] A página `migrations/0001_bootstrap.md` existe e cita o arquivo.

## Fora de escopo

Não criar dados de conteúdo, não trocar `SCHEMA_VERSION` e não aplicar em produção.

## Risco

O `down` que remove schema pode apagar objeto de outro arquivo se a ordem estiver errada; o teste de ciclo é obrigatório.

## Depende de

WYDDB-014, WYDDB-028.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`V` **`cargo test --test reversibilidade_pg`: 3 passed; 0 failed** (2026-12-02) contra **PostgreSQL
17.12 real** (`WYD_DB_TEST_CONTAINER`, container vazio + papéis de `provision apply`):
`ciclo_up_down_up_em_pg17` aplica os 28 `up`, confere os quatro schemas, desfaz os 28 `down`, exige
`count(*) = 0` em `pg_namespace` e reaplica os 28 `up` comparando o inventário de tabelas, views,
sequências, índices, funções, triggers e constraints — idêntico ao primeiro `up`.

`V` **`cargo test --test contrato_migrations`: 9 passed; 0 failed** (2026-12-02), incluindo
`serie_viva_respeita_a_forma_com_contiguidade_pendente`, `cap03_fk_futura_reprova`,
`cap05_seed_em_arquivo_de_ddl_reprova`, `cap06_constraint_anonima_reprova` e
`cap07_tipo_proibido_reprova`. O arquivo é `crates/wyd-db/migrations/0001_bootstrap.sql`
(`-- migrate:up`/`-- migrate:down`), citado em `migrations/0001_bootstrap.md` §1; `grep -E
'ALTER TABLE|INSERT INTO'` no arquivo não encontra nada (os quatro `ALTER DEFAULT PRIVILEGES` são o
DDL aprovado de `ddl-confirmado.md` §3, não migração de schema anterior).
