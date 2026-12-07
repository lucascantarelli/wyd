# WYDDB-016 — concentrar SQL de repositório em repo/pg.rs

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02) — implementado em `crates/wyd-db/src/repo/pg.rs`, com prova em
`crates/wyd-db/tests/sistema/repo_casos.rs` (dentro do alvo `sistema_pg`).

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 3 — decomposição de portas e separação de SQL


## Contexto

As operações de repositório estão planejadas em módulos por agregado, mas o SQL precisa de um dono único para não se espalhar por `people`, `characters` e `sessions`.

## Entregável

Definir o contrato de `repo/pg.rs` como ponto de SQL e mover as consultas dos módulos de repositório para lá, sem criar porta nova sem desenho.

## DoD

- [x] `grep -rn sqlx::query crates/wyd-db/src` mostra só `repo/pg.rs` (23), `migrate/adapter/pg.rs` (10) e `provision/adapter/pg.rs` (1).
- [x] `repo/*.rs` e `transfer/save.rs` chamam funções de `repo/pg.rs`; nenhum monta SQL (`grep` fora de `pg.rs` volta vazio).
- [x] As páginas `src/repo/characters.md`, `sessions.md`, `grants.md`, `delivery.md`, `pg.md` e `src/transfer/save.md` foram escritas junto com a API.
- [x] O contrato de cada operação está na página do módulo; `pg.md` só descreve a regra do arquivo de SQL.

## Fora de escopo

Não redesenhar as operações de repositório, não criar cache e não implementar CRUD que não tenha contrato.

## Risco

Concentrar SQL sem contrato pode virar um módulo gigante; a issue limita o escopo ao movimento, não a novas operações.

## Depende de

WYDDB-002, WYDDB-003.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do `grep -rn sqlx::query crates/wyd-db/src` (só `repo/pg.rs` e os dois adapters), diff dos
módulos e páginas de `src/repo-*` sincronizadas. Executado em 2026-12-02.
