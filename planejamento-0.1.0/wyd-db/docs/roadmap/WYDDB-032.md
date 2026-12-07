# WYDDB-032 — testar stack de capacidades

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-29

**Estado:** aceito (2026-12-02) — alvo implementado, 6/6 verdes no PG 17

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 6 — testes de lacuna e harness


## Contexto

A matriz `CAP-nn` liga requisito a alvo; sem um alvo que a execute, a cobertura é declaração sem prova.

## Entregável

Criar `sistema_stack_caps` para executar os cenários da matriz `CAP-nn`, um por capacidade, e falhar quando uma capacidade não tiver cenário.

## DoD

- [x] Cada linha `CAP-nn` tem cenário e alvo declarados.
- [x] Uma capacidade sem cenário reprova o alvo, não passa vazio.
- [x] O teste usa banco real e dado isolado.
- [x] A saída lista capacidade, cenário e resultado.

## Fora de escopo

Não inventar capacidades, não definir cobertura percentual e não substituir os alvos de contrato/sistema.

## Risco

A matriz existe desde 2026-11-24 (`specs/regras/capacidades.md`); medido em 2026-11-29, são **39**
capacidades, **24** cobertas por teste executado (2026-12-02). O risco agora é o inverso: cenário escrito
sem capacidade, ou capacidade declarada coberta sem cenário executado.

## Depende de

WYDDB-030 e WYDDB-031; a matriz `CAP-nn` está escrita em `specs/regras/capacidades.md` desde 2026-11-24.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Matriz versionada e saída do alvo.

**Registrado em 2026-12-02:** `cargo test --test sistema_stack_caps`, 6/6 verdes em 0,77 s contra o
container `wyd-repo-pg` (PG 17); a matriz imprimiu as 39 linhas `CAP-nn → cenário → alvo`, e a pilha real
(login → personagem → save → grant → dreno) entregou o item. `CAP-20`–`CAP-23` passam a contar como
cobertas (total 24/39).
