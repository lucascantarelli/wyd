# WYDDB-015 — separar Catalog e Script no provisionamento

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 3 — decomposição de portas e separação de SQL


## Contexto

Ler o cluster e aplicar o script são operações diferentes; juntá-las numa porta gorda impede testar o plano sem executar SQL.

## Entregável
**Sem arquivo no repositório:** `provision/port/catalog.rs`, `script.rs` — caminho planejado (ou nome do legado citado como referência); nenhum desses arquivos está versionado hoje.

Implementar `provision/port/catalog.rs` e `script.rs` e o `PgProvisionAdapter` que implementa as duas, com `Catalog` só leitura e `Script` aplicando o texto de `render()`.

## DoD

- [x] `plan`/`check` usam `Catalog` e nunca `Script`.
- [x] `apply` chama `render()` e entrega o texto ao `Script`.
- [x] O adapter compartilha o pool, mas não expõe `sqlx` às camadas de cima.
- [x] Teste com `FakeCatalog`/`FakeScript` cobre os quatro comandos.

## Fora de escopo

Não executar em cluster de produção e não decidir RLS ou `pg_hba.conf`. O golden e a CLI, que esta
página listava como fora de escopo em 2026-11-22, entraram em 2026-12-02 pelo bloco 3, conforme
`src/provision/spec.md` §5–§8, que já os atribuía a `WYDDB-015`.

## Risco

O adapter pode ser tentado a fazer parse do SQL; `render` é a única fonte do texto.

## Depende de

WYDDB-003, WYDDB-007.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

- `PgProvisionAdapter` em `crates/wyd-db/src/provision/adapter/pg.rs` (Catalog + Script, pool único).
- Golden em `crates/wyd-db/tests/golden/roles.sql`, provado por `render_matches_golden` e pelos testes de invariantes em `src/provision/domain/spec.rs`.
- CLI em `crates/wyd-db/src/bin/wyd-db.rs`, com `interpreta_render_com_check_e_arquivo`, `render_divergente_sai_3`, `arquivo_ausente_sai_2` e `drift_sai_4_e_plano_limpo_sai_0`.
- Alvo real `provision_pg` (`crates/wyd-db/tests/provision/provision_pg.rs`, job `pg / provision`):
  - `apply_cria_os_seis_papeis_e_a_segunda_execucao_e_noop`;
  - `login_divergente_bloqueia_apply_com_codigo_4_sem_alterar_papel`.
- Execução manual em PostgreSQL 17.12: `plan` 7 passos, `apply` 7, `check` 0, `render --check` 0/3, drift 4 (2026-12-02).
