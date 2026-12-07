# WYDCORE-F3 — IA e capacidades

> Pergunta: "o que a fatia F3 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-core`
> Base: `docs/roadmap/roadmap.md` fatia F3; `docs/specs/requisitos.md` (`RF-CORE-006`, `RF-CORE-007`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-02)

**Concluída:** 2026-12-04, com a prova do DoD registrada no PR do lote.

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F3 — IA e capacidades
**Fase:** 3


## Contexto

A fatia F3 do `wyd-core` cobre iA de mob, skills, classes, quests (modelo) e existe para
cumprir `RF-CORE-006`, `RF-CORE-007` sem antecipar a fatia seguinte.

## Entregável

IA de mob, skills, classes, quests (modelo)

## DoD

- [ ] comportamento por classe coberto por teste.
- [ ] catálogo fechado (sem placeholder).

## Fora de escopo

implementação de conteúdo

## Depende de

F1; catálogo funcional

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F3 concluída em `docs/roadmap/roadmap.md`.
