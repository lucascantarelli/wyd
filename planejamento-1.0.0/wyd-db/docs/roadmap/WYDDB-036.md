# WYDDB-036 — escrever 0002_ops_audit.sql

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 7 — migrations e evolução de schema


## Contexto

Auditoria e tentativa de login são a trilha de operação; precisam nascer cedo e sem FK para tabela futura.

## Entregável

Escrever `0002_ops_audit.sql` com `ops.audit_log` e `ops.login_attempt`, incluindo `actor_kind`/`actor_id`/`actor_ref`, CHECKs e índice, conforme `ddl-confirmado.md` §5.3–§5.4.

## DoD

- [x] `up` cria as duas tabelas com constraints nomeadas; `down` as remove.
- [x] Nenhuma FK para tabela criada depois.
- [x] O teste de contrato passa e o teste de sistema prova um CHECK violado.
- [x] A página `migrations/0002_ops_audit.md` existe.

## Fora de escopo

Não implementar retenção, partição ou exportação de auditoria.

## Risco

A trilha pode conter PII; o DDL e a página não devem gravar e-mail cru, só hash quando for o caso.

## Depende de

WYDDB-035.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`V` **`cargo test --test sistema_pg`: 15 passed; 0 failed** (2026-12-02) contra **PostgreSQL 17.12
real**; o teste nomeado `audit_log_e_login_attempt_reprovam_check_nomeado` prova
`ck_audit_log_actor_kind` e `ck_login_attempt_identifier` com SQLSTATE `23514` e o nome da
constraint, e aceita uma linha válida em cada tabela antes de limpar.

`V` **`cargo test --test contrato_migrations`: 9 passed** (2026-12-02);
`cap03_fk_futura_reprova` e `serie_viva_respeita_a_forma_com_contiguidade_pendente` cobrem a
ausência de FK para arquivo posterior. O `down` derruba as quatro tabelas (`down_completo`) e o
ciclo real `ciclo_up_down_up_em_pg17` (3 passed) reaplica a série inteira. Arquivo:
`crates/wyd-db/migrations/0002_ops_audit.sql`, citado em `migrations/0002_ops_audit.md` §1.
