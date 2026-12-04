# WYDSIM-F2 — Simulações determinísticas

> Pergunta: "o que a fatia F2 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-sim`
> Base: `docs/roadmap/roadmap.md` fatia F2; `docs/specs/requisitos.md` (`RF-SIM-005`, `RF-SIM-006`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-02)

**Concluída:** 2026-12-04, com a prova do DoD registrada no PR do lote.

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F2 — Simulações determinísticas
**Fase:** 2


## Contexto

A fatia F2 do `wyd-sim` cobre simulação de cenário com seed, relatório e existe para
cumprir `RF-SIM-005`, `RF-SIM-006` sem antecipar a fatia seguinte.

## Entregável

simulação de cenário com seed, relatório

## DoD

- [ ] mesmo seed produz mesmo relatório.
- [ ] relatório citável por hash.

## Fora de escopo

IA de mob

## Depende de

F1; catálogo funcional

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F2 concluída em `docs/roadmap/roadmap.md`.
